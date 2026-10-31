use cansim_workspace_local::{parse_virtual_project_json, serialize_virtual_project_json};

const EXAMPLE: &[u8] = include_bytes!("../../../examples/virtual-project/two-can-networks.json");

#[test]
fn canonical_project_round_trips_and_rejects_unsupported_near_misses() {
    let project = parse_virtual_project_json(EXAMPLE).unwrap();
    assert_eq!(project.spec().networks.len(), 2);
    assert_eq!(project.spec().participants.len(), 5);
    let encoded = serialize_virtual_project_json(&project).unwrap();
    assert_eq!(parse_virtual_project_json(&encoded).unwrap(), project);
    let text = std::str::from_utf8(EXAMPLE).unwrap();
    for bad in [
        text.replacen("\"protocol\": \"can\"", "\"protocol\": \"lin\"", 1),
        text.replacen("\"mode\": \"virtual\"", "\"mode\": \"physical\"", 1),
        text.replacen("\"revision\": \"1\"", "\"revision\": \"01\"", 1),
        text.replacen("\"revision\": \"1\"", "\"revision\": 1", 1),
        text.replacen(
            "\"network_id\": \"can_a\"",
            "\"network_id\": \"missing\"",
            1,
        ),
        text.replacen("\"version\": 1", "\"version\": 1, \"version\": 1", 1),
        text.replacen(
            "\"mode\": \"virtual\"",
            "\"mode\": \"virtual\", \"unknown\": true",
            1,
        ),
    ] {
        assert!(parse_virtual_project_json(bad.as_bytes()).is_err(), "{bad}");
    }
}

#[test]
fn largest_valid_project_can_be_serialized_and_sent_as_a_bounded_tool_argument() {
    use serde_json::json;
    let id = |i: usize| format!("n{i:03}{}", "x".repeat(60));
    let networks: Vec<_> = (0..16)
        .map(|i| json!({"id":id(i),"protocol":"can","fd_enabled":true}))
        .collect();
    let participants: Vec<_> = (0..32).map(|i| json!({"id":id(i),"ports":[{"id":id(0),"protocol":"can"},{"id":id(1),"protocol":"can"}]})).collect();
    let connections: Vec<_> = (0..32)
        .flat_map(|i| {
            (0..2).map(
                move |p| json!({"participant_id":id(i),"port_id":id(p),"network_id":id(i % 16)}),
            )
        })
        .collect();
    let doc = json!({"version":1,"project_id":id(0),"revision":u64::MAX.to_string(),"name":"\"".repeat(128),"mode":"virtual","networks":networks,"participants":participants,"connections":connections});
    let project = parse_virtual_project_json(&serde_json::to_vec(&doc).unwrap()).unwrap();
    let serialized = serialize_virtual_project_json(&project).unwrap();
    assert_eq!(parse_virtual_project_json(&serialized).unwrap(), project);
    let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cansim_virtual_project_validate","arguments":{"document":String::from_utf8(serialized).unwrap()}}});
    assert!(serde_json::to_vec(&request).unwrap().len() < 65536);
}
