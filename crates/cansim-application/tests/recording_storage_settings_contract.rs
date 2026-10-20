use std::path::PathBuf;

use cansim_application::{
    MAX_RECORDING_DIRECTORY_BYTES, RecordingStorageSettings, RecordingStorageSettingsError,
};

fn default_path() -> PathBuf {
    std::env::temp_dir()
        .join("cansim-policy-only")
        .join("recordings")
}

#[test]
fn default_and_override_resolve_without_touching_storage_or_an_existing_snapshot() {
    let default = default_path();
    let original = RecordingStorageSettings::resolve(&default, None).unwrap();
    assert_eq!(original.default_directory(), default);
    assert_eq!(original.custom_directory(), None);
    assert_eq!(original.effective_directory(), default);
    let custom = default.with_file_name("custom recordings");
    let custom_text = custom.to_str().unwrap();
    let changed = RecordingStorageSettings::resolve(&default, Some(custom_text)).unwrap();
    assert_eq!(changed.custom_directory(), Some(custom.as_path()));
    assert_eq!(changed.effective_directory(), custom);
    assert_eq!(
        original.effective_directory(),
        default,
        "a capture's copied destination cannot change with a new setting"
    );
    assert_eq!(
        RecordingStorageSettings::resolve(&default, None).unwrap(),
        original
    );
}

#[test]
fn invalid_custom_directories_are_refused_without_fallback_or_shell_expansion() {
    let long = format!(
        "{}{}",
        default_path().display(),
        "x".repeat(MAX_RECORDING_DIRECTORY_BYTES)
    );
    for invalid in [
        "",
        "relative/recordings",
        "~/recordings",
        "$HOME/recordings",
        "\0",
        &long,
    ] {
        assert_eq!(
            RecordingStorageSettings::resolve(default_path(), Some(invalid)),
            Err(RecordingStorageSettingsError::InvalidCustomDirectory)
        );
    }
    let embedded_nul = format!("{}\0tail", default_path().display());
    assert_eq!(
        RecordingStorageSettings::resolve(default_path(), Some(&embedded_nul)),
        Err(RecordingStorageSettingsError::InvalidCustomDirectory)
    );
}

#[test]
fn invalid_host_default_is_not_hidden_by_a_valid_override() {
    assert_eq!(
        RecordingStorageSettings::resolve("relative", Some(default_path().to_str().unwrap())),
        Err(RecordingStorageSettingsError::InvalidDefaultDirectory)
    );
}

#[test]
fn size_policy_is_start_bound_and_independent_of_directory_or_old_snapshots() {
    use cansim_physical::recording_size::{RecordingSizePolicy, TraceLimitBehavior};
    let original = RecordingStorageSettings::resolve(default_path(), None).unwrap();
    assert_eq!(original.size_policy().max_trace_bytes(), 64 * 1024 * 1024);
    assert_eq!(original.size_policy().max_run_bytes(), 1024 * 1024 * 1024);
    assert_eq!(
        original.size_policy().trace_limit_behavior(),
        TraceLimitBehavior::StopRecording
    );
    let changed = original.clone().with_size_policy(
        RecordingSizePolicy::new(32768, 1000000, TraceLimitBehavior::ContinueLinkedTrace).unwrap(),
    );
    assert_eq!(
        changed.effective_directory(),
        original.effective_directory()
    );
    assert_eq!(changed.size_policy().max_trace_bytes(), 32768);
    assert_ne!(changed.size_policy(), original.size_policy());
}
