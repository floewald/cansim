#[cfg(test)]
mod tests {
    use super::*;
    fn path(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "cansim-probe-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    #[test]
    fn rejects_existing_relative_invalid_profile_and_bounds() {
        let root = path("existing");
        std::fs::create_dir(&root).unwrap();
        assert!(run_probe(&root, "fd64", 1).is_err());
        assert!(run_probe(std::path::Path::new("relative"), "fd64", 1).is_err());
        let unused = path("invalid");
        assert!(run_probe(&unused, "other", 1).is_err());
        assert!(!unused.exists());
        assert!(run_probe(&unused, "fd64", 1025).is_err());
        assert!(!unused.exists());
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn empty_and_small_profiles_save_restart_and_match() {
        for (profile, count) in [("classic8", 0), ("classic8", 3), ("fd64", 3)] {
            let root = path(profile);
            let result = run_probe(&root, profile, count).unwrap();
            assert_eq!(result["retained"], count);
            assert_eq!(result["exact_match"], true);
            assert_eq!(result["limit_disposition"], "not_requested");
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn fd_full_limit_retains_exact_original_prefix() {
        let root = path("fd-full");
        let result = run_probe(&root, "fd64", 1024).unwrap();
        assert_eq!(result["retained"], 1024);
        assert_eq!(result["exact_match"], true);
        assert_eq!(result["limit_disposition"], "expected_frame_limit");
        std::fs::remove_dir_all(root).unwrap();
    }
}

use cansim_workspace_local::{
    ConfiguredHistoryFilterDto, ConfiguredHistoryQueryDto, ConfiguredOperation,
    ConfiguredWorkspace, configured_document_sha256,
};
use serde_json::{Value, json};
use std::{
    path::Path,
    time::{Duration, Instant},
};

fn elapsed(start: Instant) -> u128 {
    start.elapsed().as_micros()
}
fn job(owner: &ConfiguredWorkspace, admission: Value) -> Result<Value, String> {
    let id = admission["id"].as_str().ok_or("missing job ID")?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let state = owner.archive_job(id)?;
        match state["phase"].as_str() {
            Some("complete") => return Ok(state),
            Some("failed") => return Err(format!("archive job failed: {}", state["error"])),
            Some("running") if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(2))
            }
            Some("running") => {
                return Err(
                    "archive job polling deadline reached; job may still be running".into(),
                );
            }
            _ => return Err(format!("unexpected archive job state: {state}")),
        }
    }
}
fn document(profile: &str) -> Result<String, String> {
    let mut doc: Value = serde_json::from_str(include_str!(
        "../../../examples/servo-workbench/mixed-fd.bench.json"
    ))
    .map_err(|e| e.to_string())?;
    let mut node = doc["nodes"][0].clone();
    node["behavior"] = json!({"kind":"periodic","period_ms":1});
    if profile == "classic8" {
        doc["can_mode"] = json!("classic");
        node["message"]["data"] = json!((0u8..8).collect::<Vec<_>>());
        node["message"]
            .as_object_mut()
            .ok_or("missing message")?
            .remove("fd");
    }
    doc["nodes"] = json!([node]);
    let positions = doc["placement"].as_array().ok_or("missing placement")?;
    doc["placement"] = json!([positions[0], positions[1], positions[2], positions[3]]);
    serde_json::to_string(&doc).map_err(|e| e.to_string())
}
fn run_probe(root: &Path, profile: &str, count: usize) -> Result<Value, String> {
    if !root.is_absolute() || !matches!(profile, "classic8" | "fd64") || count > 1024 {
        return Err(
            "expected absolute new output directory, classic8|fd64 and frame count 0..1024".into(),
        );
    }
    // create_dir is an atomic new-path admission: never overwrite or reuse a previous run.
    std::fs::create_dir(root).map_err(|e| format!("create new output directory: {e}"))?;
    let document = document(profile)?;
    let mut owner = ConfiguredWorkspace::default();
    owner.bind_archive_root(root.to_path_buf())?;
    let started = owner.start(&owner.scope(), &document, None)?;
    let token = started["sessionId"]
        .as_str()
        .ok_or("missing session")?
        .to_owned();
    let generation = Instant::now();
    let mut remaining = count;
    while remaining > 0 {
        let step = remaining.min(1000);
        owner.operate(
            &owner.scope(),
            &token,
            ConfiguredOperation::Advance {
                delta_ms: step as u64,
            },
        )?;
        remaining -= step;
    }
    let limit_disposition = if count == 1024 {
        let error = match owner.operate(
            &owner.scope(),
            &token,
            ConfiguredOperation::Advance { delta_ms: 1 },
        ) {
            Err(error) => error,
            Ok(_) => return Err("1025th frame unexpectedly accepted".into()),
        };
        if !error.contains("frame limit") {
            return Err(format!("unexpected limit error: {error}"));
        }
        "expected_frame_limit"
    } else {
        "not_requested"
    };
    let generation_us = elapsed(generation);
    let live_snapshot = owner.get(&token)?;
    let live = live_snapshot["observations"]
        .as_array()
        .ok_or("missing live observations")?
        .clone();
    if live.len() != count {
        return Err("live retained count mismatch".into());
    }
    let expected_data = if profile == "fd64" {
        json!((0u8..64).collect::<Vec<_>>())
    } else {
        json!((0u8..8).collect::<Vec<_>>())
    };
    let mut previous = 0;
    for (i, row) in live.iter().enumerate() {
        let seq = row["sequence"].as_u64().ok_or("invalid live sequence")?;
        if seq <= previous
            || row["time_ns"] != (i as u64 + 1) * 1_000_000
            || row["source"] != "fd_publisher"
            || row["can_id"] != 1280
            || row["data"] != expected_data
        {
            return Err("live payload, identity, order or timing mismatch".into());
        }
        if profile == "fd64"
            && (row["frame_form"] != "fd_data"
                || row["dlc"] != 15
                || row["fd_flags"] != json!({"bit_rate_switch":true,"error_state_indicator":false}))
        {
            return Err("live FD metadata mismatch".into());
        }
        previous = seq;
    }
    let stop_started = Instant::now();
    owner.stop(&owner.scope(), &token)?;
    let stop_us = elapsed(stop_started);
    let save_started = Instant::now();
    let save = owner.archive_save(&owner.scope(), &token)?;
    let saved = job(&owner, save)?;
    let save_us = elapsed(save_started);
    let recording_id = saved["result"]["recording_id"]
        .as_str()
        .ok_or("missing recording ID")?
        .to_owned();
    let archive_path = root.join(format!("{recording_id}.cscr"));
    let file = std::fs::read(&archive_path).map_err(|e| e.to_string())?;
    let mut reader = ConfiguredWorkspace::default();
    reader.bind_archive_root(root.to_path_buf())?;
    let open_started = Instant::now();
    let admission = reader.archive_open(&recording_id)?;
    let opened = job(&reader, admission)?;
    let open_us = elapsed(open_started);
    let open_id = opened["id"].as_str().ok_or("missing open ID")?;
    let mut historical = Vec::new();
    while historical.len() < count {
        let page = reader.archive_page(open_id, "observations", historical.len(), 128)?;
        let rows = page["rows"].as_array().ok_or("missing history page")?;
        if rows.is_empty() {
            return Err("unexpected empty history page".into());
        }
        historical.extend(rows.iter().cloned());
    }
    if live != historical {
        return Err("reopened rows differ from live snapshot".into());
    }
    let query_started = Instant::now();
    let mut query_ranges = Vec::new();
    for index in if count == 0 {
        vec![]
    } else {
        vec![0, count / 2, count - 1]
    } {
        let time = live[index]["time_ns"]
            .as_u64()
            .ok_or("missing row time")?
            .to_string();
        let query = ConfiguredHistoryQueryDto {
            job_id: open_id.into(),
            filter: ConfiguredHistoryFilterDto {
                from_ns: Some(time.clone()),
                to_ns: Some(time),
                ..Default::default()
            },
            offset: 0,
            limit: 128,
        };
        let result = reader.archive_query(&query)?;
        let row = &result["rows"][0];
        let mut expected = live[index].clone();
        expected["sequence"] = json!(
            expected["sequence"]
                .as_u64()
                .ok_or("invalid sequence")?
                .to_string()
        );
        expected["time_ns"] = json!(
            expected["time_ns"]
                .as_u64()
                .ok_or("invalid time")?
                .to_string()
        );
        if result["matched"] != 1 || *row != expected {
            return Err("query result mismatch".into());
        }
        query_ranges.push(index);
    }
    let query_us = elapsed(query_started);
    let rows_bytes = serde_json::to_vec(&live).map_err(|e| e.to_string())?;
    Ok(
        json!({"format":"cansim-configured-recording-load-v1","profile":profile,"requested":count,"retained":live.len(),"limit_disposition":limit_disposition,"exact_match":true,"document_sha256":configured_document_sha256(document.as_bytes()),"live_rows_sha256":configured_document_sha256(&rows_bytes),"reopened_rows_sha256":configured_document_sha256(&serde_json::to_vec(&historical).map_err(|e| e.to_string())?),"archive_sha256":configured_document_sha256(&file),"archive_bytes":file.len(),"recording_id":recording_id,"query_indices":query_ranges,"elapsed_us":{"generation_including_operate_snapshot_projection":generation_us,"stop":stop_us,"save_and_poll":save_us,"open_and_poll":open_us,"query_three":query_us},"build":{"debug_assertions":cfg!(debug_assertions),"os":std::env::consts::OS,"arch":std::env::consts::ARCH},"live_source":"bounded ConfiguredWorkspace::get snapshot","limits":"virtual deterministic frames; not physical rate, continuous recording, RSS or crash durability"}),
    )
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let result = if args.len() == 4 {
        args[3]
            .parse::<usize>()
            .map_err(|_| "frame count must be an integer".to_string())
            .and_then(|n| run_probe(Path::new(&args[1]), &args[2], n))
    } else {
        Err("usage: configured-recording-load ABSOLUTE_NEW_DIRECTORY classic8|fd64 COUNT".into())
    };
    match result {
        Ok(report) => println!("{report}"),
        Err(error) => {
            eprintln!("configured recording probe failed: {error}");
            std::process::exit(1);
        }
    }
}
