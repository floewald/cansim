//! Build-script-only Git observation. Never invoked by a running desktop app.
use std::path::Path;
#[cfg(not(test))]
use std::process::Command;

fn repository_root_matches(root: &Path, reported: Option<&[u8]>) -> bool {
    let actual = reported
        .and_then(|b| std::str::from_utf8(b).ok())
        .and_then(|s| Path::new(s.trim()).canonicalize().ok());
    root.canonicalize()
        .ok()
        .zip(actual)
        .is_some_and(|(a, b)| a == b)
}

#[cfg(not(test))]
fn git(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}
fn values(revision: Option<&str>, status: Option<&str>) -> (String, &'static str) {
    let revision = revision
        .map(str::trim)
        .filter(|r| matches!(r.len(), 40 | 64) && r.bytes().all(|b| b.is_ascii_hexdigit()));
    let state = match (revision, status) {
        (Some(_), Some(s)) if s.trim().is_empty() => "clean",
        (Some(_), Some(_)) => "modified",
        _ => "unknown",
    };
    (revision.unwrap_or("unknown").to_owned(), state)
}
#[cfg(not(test))]
pub fn emit(root: &Path) {
    println!(
        "cargo:rustc-env=CANSIM_BUILD_PROFILE={}",
        std::env::var("PROFILE").unwrap_or("unknown".into())
    );
    for path in ["src", "build.rs", "build_provenance.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }
    // A source export nested in another checkout must not claim that parent's
    // revision as this app's provenance. Linked worktrees still match their root.
    if !repository_root_matches(
        root,
        git(root, &["rev-parse", "--show-toplevel"]).as_deref(),
    ) {
        println!("cargo:rustc-env=CANSIM_SOURCE_REVISION=unknown");
        println!("cargo:rustc-env=CANSIM_SOURCE_STATUS=unknown");
        return;
    }
    let revision = git(root, &["rev-parse", "HEAD"]);
    let status = git(
        root,
        &["status", "--porcelain=v1", "--untracked-files=normal"],
    );
    let (revision, status) = values(
        revision
            .as_deref()
            .and_then(|b| std::str::from_utf8(b).ok()),
        status.as_deref().and_then(|b| std::str::from_utf8(b).ok()),
    );
    println!("cargo:rustc-env=CANSIM_SOURCE_REVISION={revision}");
    println!("cargo:rustc-env=CANSIM_SOURCE_STATUS={status}");
    // Watch source, not target/artifacts: no recursive workspace-root watcher
    // and no runtime Git query. Index/refs also refresh receipt-only commits.
    if let Some(files) = git(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    ) {
        for file in files.split(|b| *b == 0).filter(|b| !b.is_empty()) {
            if let Ok(name) = std::str::from_utf8(file)
                && !name.contains(['\n', '\r'])
            {
                println!("cargo:rerun-if-changed={}", root.join(name).display());
            }
        }
    }
    for name in ["HEAD", "index", "packed-refs"] {
        watch_git_path(root, name);
    }
    if let Some(reference) = git(root, &["symbolic-ref", "-q", "HEAD"])
        && let Ok(reference) = std::str::from_utf8(&reference)
    {
        watch_git_path(root, reference.trim());
    }
}
#[cfg(not(test))]
fn watch_git_path(root: &Path, name: &str) {
    if let Some(path) = git(root, &["rev-parse", "--git-path", name])
        && let Ok(path) = std::str::from_utf8(&path)
        && !path.trim().contains(['\n', '\r'])
    {
        let path = root.join(path.trim());
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_provenance_rejects_an_unrelated_parent_checkout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        assert!(repository_root_matches(
            &root,
            Some(root.to_str().unwrap().as_bytes())
        ));
        assert!(!repository_root_matches(
            &root,
            Some(root.parent().unwrap().to_str().unwrap().as_bytes())
        ));
        assert!(!repository_root_matches(&root, None));
    }
    #[test]
    fn build_provenance_distinguishes_dirty_clean_and_missing_git() {
        let sha = "1".repeat(40);
        assert_eq!(values(Some(&sha), Some("")), (sha.clone(), "clean"));
        assert_eq!(
            values(Some(&sha), Some(" M src/x\n?? new.rs\n")),
            (sha.clone(), "modified")
        );
        assert_eq!(values(Some(&sha), None), (sha, "unknown"));
        assert_eq!(values(None, None), ("unknown".into(), "unknown"));
        assert_eq!(
            values(Some("bad\ncargo:rustc-env=FAKE=1"), Some("")),
            ("unknown".into(), "unknown")
        );
    }
}
