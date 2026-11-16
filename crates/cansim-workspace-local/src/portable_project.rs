//! Explicit local folder import. File identity is checked before installing a binding.
use cansim_application::{ConfiguredNodeReport, ServoWorkbenchDefinition};
use cansim_definition::{
    FrameDecodeOutcome,
    arxml::{ArxmlDefinition, import_arxml},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::Read,
    path::{Component, Path},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    path: String,
    sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Signal {
    message: String,
    name: String,
    source: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    bench: Reference,
    arxml: Reference,
    panel_source: Reference,
    panel: Reference,
    signal: Signal,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PortablePanel {
    pub title: String,
    pub control_label: String,
    pub control_node: String,
    pub value_label: String,
    pub message: String,
    pub signal: String,
}
#[derive(Debug)]
pub struct PortableProject {
    pub bench: ServoWorkbenchDefinition,
    pub bench_sha256: String,
    pub arxml_sha256: String,
    pub panel_sha256: String,
    pub panel_definition_sha256: String,
    pub panel: PortablePanel,
    pub panel_source_text: String,
    pub panel_document_text: String,
    pub bench_source_text: String,
    definition: ArxmlDefinition,
    message: String,
    signal: String,
    source: String,
}
fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    // Opening a FIFO must never hang an interactive project preview.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err(format!("{} exceeds {limit} bytes", path.display()));
    }
    Ok(bytes)
}
fn source(root: &Path, reference: &Reference, limit: usize) -> Result<Vec<u8>, String> {
    let path = Path::new(&reference.path);
    if path.as_os_str().is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err("project references must be relative paths inside the folder".into());
    }
    let resolved = root
        .join(path)
        .canonicalize()
        .map_err(|e| format!("{}: {e}", reference.path))?;
    if !resolved.starts_with(root) {
        return Err("project reference escapes folder".into());
    }
    let bytes = read_bounded(&resolved, limit)?;
    if crate::configured_document_sha256(&bytes) != reference.sha256 {
        return Err(format!(
            "{} changed: SHA-256 does not match project",
            reference.path
        ));
    }
    Ok(bytes)
}
/// Validate every referenced file and the requested matrix binding before returning a replacement.
/// Python source is read only and never executed.
pub fn load_portable_project(folder: &Path) -> Result<PortableProject, String> {
    let root = folder.canonicalize().map_err(|e| e.to_string())?;
    let manifest_path = root
        .join("project.json")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !manifest_path.starts_with(&root) {
        return Err("project manifest escapes folder".into());
    }
    let manifest: Manifest =
        serde_json::from_slice(&read_bounded(&manifest_path, 16384)?).map_err(|e| e.to_string())?;
    if manifest.version != 1 {
        return Err("unsupported project version".into());
    }
    let bench_bytes = source(&root, &manifest.bench, crate::MAX_SERVO_WORKBENCH_BYTES)?;
    let arxml = source(&root, &manifest.arxml, 32768)?;
    let panel_source_text = String::from_utf8(source(&root, &manifest.panel_source, 65536)?)
        .map_err(|e| format!("panel source is not UTF-8: {e}"))?;
    let panel_bytes = source(&root, &manifest.panel, 16384)?;
    let panel: PortablePanel = serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let panel_document_text = String::from_utf8(panel_bytes).map_err(|e| e.to_string())?;
    let bench_source_text = std::str::from_utf8(&bench_bytes)
        .map_err(|e| e.to_string())?
        .to_owned();
    for label in [&panel.title, &panel.control_label, &panel.value_label] {
        if label.is_empty()
            || label.len() > 100
            || label.trim() != label
            || label.chars().any(char::is_control)
        {
            return Err("panel labels must contain 1..100 printable bytes".into());
        }
    }
    if panel.message != manifest.signal.message || panel.signal != manifest.signal.name {
        return Err("panel value does not match the project signal binding".into());
    }
    let bench = crate::parse_servo_workbench_json(&bench_bytes)?;
    let control = bench
        .spec()
        .nodes
        .iter()
        .find(|n| n.id == panel.control_node)
        .ok_or("panel control node missing")?;
    if !matches!(
        control.behavior,
        cansim_application::ServoNodeBehavior::OnDemand
    ) || control.message.is_none()
    {
        return Err("panel control must target an on-demand sender".into());
    }
    let xml = std::str::from_utf8(&arxml).map_err(|e| e.to_string())?;
    let definition = import_arxml(xml).map_err(|e| e.to_string())?;
    let matches: Vec<_> = definition
        .channels()
        .iter()
        .flat_map(|c| c.messages())
        .filter(|m| {
            m.name() == manifest.signal.message
                && m.signals().iter().any(|s| s.name() == manifest.signal.name)
        })
        .collect();
    if matches.len() != 1 {
        return Err("project signal must identify exactly one message and signal".into());
    }
    let node = bench
        .spec()
        .nodes
        .iter()
        .find(|n| n.id == manifest.signal.source)
        .ok_or("project signal source node is missing")?;
    let message = node
        .message
        .as_ref()
        .ok_or("project signal source has no frame")?;
    if u32::from(message.can_id) != matches[0].identifier()
        || message.data.len() != usize::from(matches[0].payload_length())
        || matches[0].frame_form()
            != if message.fd.is_some() {
                cansim_core::CanFrameForm::FdData
            } else {
                cansim_core::CanFrameForm::ClassicData
            }
    {
        return Err(
            "project signal definition does not match source frame ID, form and length".into(),
        );
    }
    Ok(PortableProject {
        bench,
        bench_sha256: manifest.bench.sha256,
        arxml_sha256: manifest.arxml.sha256,
        panel_sha256: manifest.panel_source.sha256,
        panel_definition_sha256: manifest.panel.sha256,
        panel,
        panel_source_text,
        panel_document_text,
        bench_source_text,
        definition,
        message: manifest.signal.message,
        signal: manifest.signal.name,
        source: manifest.signal.source,
    })
}
impl PortableProject {
    /// Interpret only the named source's retained original observations; never invent frames.
    pub fn signal_samples(&self, report: &ConfiguredNodeReport) -> Result<Vec<Value>, String> {
        let mut result = Vec::new();
        for o in report
            .observations
            .iter()
            .filter(|o| o.source == self.source)
        {
            let frame = o.frame()?;
            if let FrameDecodeOutcome::Decoded(decoded) = self.definition.decode(&frame) {
                if decoded.message_name() != self.message {
                    continue;
                }
                for sample in decoded
                    .samples()
                    .iter()
                    .filter(|s| s.signal_name() == self.signal)
                {
                    let mut value = json!({"message":self.message,"signal":self.signal,"raw_value":sample.raw_value().to_string(),
                        "label":sample.enum_label(),"sequence":o.sequence,"time_ns":o.time_ns,"source":o.source,
                        "can_id":o.can_id,"data":o.data,"arxml_sha256":self.arxml_sha256});
                    if o.fd.is_some() {
                        let row = crate::configured_measurement::observation_json(o, true);
                        for key in ["frame_form", "dlc", "fd_flags"] {
                            value[key] = row[key].clone();
                        }
                    }
                    result.push(value);
                }
            }
        }
        Ok(result)
    }
}
