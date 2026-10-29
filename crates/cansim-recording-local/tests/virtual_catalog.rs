use cansim_recording_local::{VirtualCatalogError, scan_virtual_catalog};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

fn root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "cansim-catalog-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn lists_only_managed_candidate_directories_without_assuming_validity() {
    let root = root();
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("virtual-12-123456-0-1")).unwrap();
    fs::create_dir(root.join("virtual-12-123456-0-2")).unwrap();
    fs::create_dir(root.join("virtual-not-a-managed-name")).unwrap();
    fs::write(root.join("virtual-12-123456-0-3"), b"not a directory").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        root.join("virtual-12-123456-0-1"),
        root.join("virtual-12-123456-0-4"),
    )
    .unwrap();
    let entries = scan_virtual_catalog(&root).unwrap();
    assert_eq!(entries, ["virtual-12-123456-0-1", "virtual-12-123456-0-2"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_root_is_empty_but_excess_candidates_are_an_explicit_error() {
    let root = root();
    assert!(scan_virtual_catalog(&root).unwrap().is_empty());
    fs::create_dir(&root).unwrap();
    for i in 1..=129 {
        fs::create_dir(root.join(format!("virtual-12-123456-0-{i}"))).unwrap();
    }
    assert!(matches!(
        scan_virtual_catalog(&root),
        Err(VirtualCatalogError::TooManyCandidates)
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_directory_filled_with_unrelated_entries_is_bounded_too() {
    let root = root();
    fs::create_dir(&root).unwrap();
    for i in 0..=1024 {
        fs::write(root.join(format!("unrelated-{i}")), b"").unwrap();
    }
    assert!(matches!(
        scan_virtual_catalog(&root),
        Err(VirtualCatalogError::TooManyEntries)
    ));
    fs::remove_dir_all(root).unwrap();
}
