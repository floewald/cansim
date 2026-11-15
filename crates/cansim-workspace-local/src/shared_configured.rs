//! JSON/portable-project adapter around the application-owned configured run.
use crate::{
    ConfiguredOperation, PortableProject, configured_document_sha256, configured_measurement_json,
    parse_servo_workbench_json,
};
use cansim_application::{
    ConfiguredNodeReport, ConfiguredRunOperation, ConfiguredRunScope, SharedConfiguredRun,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConfiguredScopeDto {
    pub instance: String,
    pub revision: String,
}
impl ConfiguredScopeDto {
    fn scope(&self) -> Result<ConfiguredRunScope, String> {
        fn number(s: &str) -> Result<u64, String> {
            if s.is_empty() || s.len() > 20 || !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err("expected unsigned decimal scope".into());
            }
            s.parse().map_err(|_| "scope out of range".into())
        }
        if self.instance.is_empty() || self.instance.len() > 128 {
            return Err("invalid instance identity".into());
        }
        Ok(ConfiguredRunScope {
            instance: self.instance.clone(),
            revision: number(&self.revision)?,
        })
    }
}
impl From<ConfiguredRunScope> for ConfiguredScopeDto {
    fn from(s: ConfiguredRunScope) -> Self {
        Self {
            instance: s.instance.to_string(),
            revision: s.revision.to_string(),
        }
    }
}
#[derive(Default)]
pub struct ConfiguredWorkspace {
    run: SharedConfiguredRun,
    current: Option<(String, String, Option<Arc<PortableProject>>)>,
    bindings: Vec<(String, Arc<PortableProject>)>,
    next_binding: u64,
    terminal: Option<Value>,
    document: Option<String>,
    archives: crate::configured_archive::ArchiveJobs,
}
impl ConfiguredWorkspace {
    pub fn scope(&self) -> ConfiguredScopeDto {
        self.run.scope().into()
    }
    pub fn bind_archive_root(&mut self, root: std::path::PathBuf) -> Result<(), String> {
        if !root.is_absolute() {
            return Err("recording root must be absolute".into());
        }
        if self.archives.root.as_ref() == Some(&root) {
            return Ok(());
        }
        if self.run.current_run().is_some() || self.archives.busy() {
            return Err("recording root cannot change while run/job is active".into());
        }
        self.archives.root = Some(root);
        Ok(())
    }
    pub fn archive_save(
        &mut self,
        scope: &ConfiguredScopeDto,
        session: &str,
    ) -> Result<Value, String> {
        if scope.scope()? != self.run.scope() {
            return Err("stale configured scope".into());
        }
        if self.run.current_run().is_some() {
            return Err("Stop the configured run before Save".into());
        }
        let terminal = self
            .terminal
            .as_ref()
            .filter(|t| t["sessionId"] == session)
            .ok_or("stale stopped run")?;
        let state = terminal["state"].clone();
        let document = self.document.clone().ok_or("missing frozen definition")?;
        let root = self.archives.root()?;
        let session = session.to_owned();
        self.archives
            .admit(&self.run.scope().instance, "save", move || {
                crate::configured_archive::save(&root, document, session, state)
            })
    }
    pub fn archive_list(&mut self) -> Result<Value, String> {
        let root = self.archives.root()?;
        self.archives
            .admit(&self.run.scope().instance, "list", move || {
                crate::configured_archive::list(&root)
            })
    }
    pub fn archive_open(&mut self, id: &str) -> Result<Value, String> {
        let root = self.archives.root()?;
        let id = id.to_owned();
        self.archives
            .admit(&self.run.scope().instance, "open", move || {
                crate::configured_archive::open(&root, &id)
            })
    }
    /// Page an already verified immutable snapshot, without disk I/O or source access.
    pub fn archive_page(
        &self,
        job: &str,
        field: &str,
        offset: usize,
        limit: usize,
    ) -> Result<Value, String> {
        if !(1..=128).contains(&limit) {
            return Err("page limit must be 1..128".into());
        }
        let receipt = self.archives.get(job)?;
        if receipt["kind"] != "open" || receipt["phase"] != "complete" {
            return Err("completed open job required".into());
        }
        let snapshot = &receipt["result"];
        let rows = match field {
            "observations" | "decisions" => snapshot["state"][field].as_array(),
            "signal_samples" => snapshot["state"]["project"]["signal_samples"].as_array(),
            _ => return Err("unknown historical field".into()),
        }
        .ok_or("historical field unavailable")?;
        if offset > rows.len() {
            return Err("page offset beyond retained history".into());
        }
        let end = offset.saturating_add(limit).min(rows.len());
        Ok(
            json!({"job_id":job,"recording_id":snapshot["recording_id"],"field":field,"rows":rows[offset..end],"next_offset":end,"retained":rows.len(),"has_more":end<rows.len(),"historical":true,"clock":"virtual","observation_time_unit":"ns"}),
        )
    }
    /// Read from the exact verified Open receipt, never a replacement/latest job.
    pub fn archive_query(&self, query: &crate::ConfiguredHistoryQueryDto) -> Result<Value, String> {
        let receipt = self.archives.get(&query.job_id)?;
        if receipt["kind"] != "open" || receipt["phase"] != "complete" {
            return Err("completed open job required".into());
        }
        crate::configured_history::query_snapshot(&receipt["result"], query)
    }
    pub fn archive_job(&self, id: &str) -> Result<Value, String> {
        self.archives.get(id)
    }
    pub fn register_project(&mut self, project: PortableProject) -> Result<String, String> {
        if self.bindings.len() >= 32 {
            return Err("portable preview limit reached; close an unused preview".into());
        }
        self.next_binding = self
            .next_binding
            .checked_add(1)
            .ok_or("binding identity exhausted")?;
        let token = format!(
            "{}:binding:{}",
            self.run.scope().instance,
            self.next_binding
        );
        self.bindings.push((token.clone(), Arc::new(project)));
        Ok(token)
    }
    pub fn release_project(&mut self, token: &str) {
        self.bindings.retain(|(id, _)| id != token);
    }
    pub fn inspect(&self) -> Result<Value, String> {
        Ok(
            json!({"scope":self.scope(),"current":self.current()?,"recording_job":self.archives.latest()?}),
        )
    }
    pub fn start(
        &mut self,
        scope: &ConfiguredScopeDto,
        document: &str,
        binding_token: Option<&str>,
    ) -> Result<Value, String> {
        let bench = parse_servo_workbench_json(document.as_bytes())?;
        let binding = match binding_token {
            Some(token) => {
                let p = self
                    .bindings
                    .iter()
                    .find(|(id, _)| id == token)
                    .map(|(_, p)| Arc::clone(p))
                    .ok_or("unknown portable project binding")?;
                if p.bench != bench {
                    return Err("portable binding does not match the run bench".into());
                }
                Some(p)
            }
            None => None,
        };
        let id = self.run.start(scope.scope()?, bench)?;
        let token = format!("{}:run:{id}", self.run.scope().instance);
        self.document = Some(document.to_owned());
        self.terminal = None;
        self.current = Some((
            token,
            configured_document_sha256(document.as_bytes()),
            binding,
        ));
        self.current()?
            .ok_or_else(|| "configured run unavailable".into())
    }
    fn run_id(&self, token: &str) -> Result<u64, String> {
        if self.current.as_ref().is_none_or(|(id, _, _)| id != token) {
            return Err("stale measurement session".into());
        }
        self.run
            .current_run()
            .ok_or_else(|| "stale measurement session".into())
    }
    fn project_report(&self, report: &ConfiguredNodeReport) -> Result<Value, String> {
        let (_, digest, binding) = self.current.as_ref().ok_or("no configured run")?;
        let mut value = configured_measurement_json(report, digest);
        value["session_id"] = json!(self.current.as_ref().map(|(id, _, _)| id));
        value["scope"] = serde_json::to_value(self.scope()).map_err(|e| e.to_string())?;
        if let Some(project) = binding {
            value["project"] = json!({"arxml_sha256":project.arxml_sha256,"panel_source_sha256":project.panel_sha256,"panel_definition_sha256":project.panel_definition_sha256,"panel":project.panel,"signal_samples":project.signal_samples(report)?});
        }
        Ok(value)
    }
    pub fn get(&self, token: &str) -> Result<Value, String> {
        self.project_report(&self.run.report(self.run_id(token)?)?)
    }
    pub fn current(&self) -> Result<Option<Value>, String> {
        if self.current.is_none() {
            return Ok(self.terminal.clone());
        }
        self.current
            .as_ref()
            .map(|(id, _, _)| {
                self.get(id)
                    .map(|state| json!({"sessionId":id,"active":true,"state":state}))
            })
            .transpose()
    }
    pub fn operate(
        &mut self,
        scope: &ConfiguredScopeDto,
        token: &str,
        operation: ConfiguredOperation,
    ) -> Result<Value, String> {
        let id = self.run_id(token)?;
        let op = match operation {
            ConfiguredOperation::Send { node_id } => ConfiguredRunOperation::Send(node_id),
            ConfiguredOperation::Advance { delta_ms } => ConfiguredRunOperation::Advance(delta_ms),
        };
        self.run.operate(scope.scope()?, id, op)?;
        self.get(token)
    }
    pub fn stop(&mut self, scope: &ConfiguredScopeDto, token: &str) -> Result<Value, String> {
        let id = self.run_id(token)?;
        let report = self.run.stop(scope.scope()?, id)?;
        let value = self.project_report(&report);
        if let Ok(state) = &value {
            self.terminal = Some(json!({"sessionId":token,"active":false,"state":state}));
        }
        self.current = None;
        value
    }
}
