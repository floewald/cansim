use cansim_application::*;
struct Remote {
    snapshot: TicketSnapshot,
    calls: Vec<&'static str>,
    uncertain: bool,
}
impl TicketRemote for Remote {
    fn site_id(&self) -> &str {
        &self.snapshot.site_id
    }
    fn fetch(&mut self, _key: &str, _field: Option<&str>) -> Result<TicketSnapshot, TicketError> {
        self.calls.push("get");
        Ok(self.snapshot.clone())
    }
    fn publish(&mut self, _id: &str, _body: &str) -> Result<String, TicketError> {
        self.calls.push("post");
        if self.uncertain {
            Err(TicketError::UncertainWrite)
        } else {
            Ok("20001".into())
        }
    }
}
fn snapshot() -> TicketSnapshot {
    TicketSnapshot {
        site_id: "fixture".into(),
        issue_id: "10001".into(),
        key: "DEMO-1".into(),
        updated: "2026-11-14T00:00:00.000+0000".into(),
        summary: "Stale status".into(),
        description_json: "null".into(),
        acceptance_field: None,
        acceptance_json: None,
        original_json: "{}".into(),
        source_digest: ticket_source_digest("{}"),
    }
}
#[test]
fn publication_is_explicit_single_attempt_and_unknown_is_never_success() {
    let snapshot = snapshot();
    let mut remote = Remote {
        snapshot: snapshot.clone(),
        calls: vec![],
        uncertain: true,
    };
    let mut draft = TicketPublication::prepare(snapshot, "LOCAL-001 is inconclusive").unwrap();
    assert!(draft.submit(&mut remote, false).is_err());
    assert!(remote.calls.is_empty());
    assert_eq!(
        draft.submit(&mut remote, true).unwrap(),
        PublicationState::Uncertain
    );
    assert_eq!(remote.calls, vec!["get", "post"]);
    assert!(draft.submit(&mut remote, true).is_err());
    assert_eq!(remote.calls.len(), 2);
}
#[test]
fn changed_identity_or_content_blocks_before_post_and_success_is_terminal() {
    for changed in ["site", "updated", "digest"] {
        let snapshot = snapshot();
        let mut remote = Remote {
            snapshot: snapshot.clone(),
            calls: vec![],
            uncertain: false,
        };
        match changed {
            "site" => remote.snapshot.site_id = "other".into(),
            "updated" => remote.snapshot.updated = "later".into(),
            _ => remote.snapshot.source_digest = "b".repeat(64),
        }
        let mut draft = TicketPublication::prepare(snapshot, "Authored summary").unwrap();
        assert_eq!(
            draft.submit(&mut remote, true).unwrap(),
            PublicationState::Blocked
        );
        assert!(!remote.calls.contains(&"post"));
        assert!(draft.submit(&mut remote, true).is_err());
    }
    let original = snapshot();
    let mut remote = Remote {
        snapshot: original.clone(),
        calls: vec![],
        uncertain: false,
    };
    let mut draft = TicketPublication::prepare(original, "Authored summary").unwrap();
    assert_eq!(
        draft.submit(&mut remote, true).unwrap(),
        PublicationState::Published {
            comment_id: "20001".into()
        }
    );
    assert!(draft.submit(&mut remote, true).is_err());
    assert!(TicketPublication::prepare(snapshot(), "").is_err());
}
