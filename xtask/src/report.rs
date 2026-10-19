//! Optional observation wrapper; the underlying gates remain authoritative.
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug)]
struct Step {
    name: &'static str,
    program: &'static str,
    args: Vec<&'static str>,
    frontend: bool,
}

fn plan(arguments: &[String]) -> Result<Vec<Step>, String> {
    let profile = match arguments {
        [profile] => profile.as_str(),
        _ => return Err("choose exactly one report profile: core, native or frontend".into()),
    };
    let step = |name, program, args, frontend| Step {
        name,
        program,
        args,
        frontend,
    };
    match profile {
        "core" => Ok(vec![step("core", "cargo", vec!["xtask", "check"], false)]),
        "native" => Ok(vec![
            step(
                "native-tests",
                "cargo",
                vec!["test", "--locked", "-p", "cansim-desktop", "--offline"],
                false,
            ),
            step(
                "native-clippy",
                "cargo",
                vec![
                    "clippy",
                    "--locked",
                    "-p",
                    "cansim-desktop",
                    "--offline",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                ],
                false,
            ),
        ]),
        "frontend" => Ok(vec![
            step("frontend-install", "npm", vec!["ci"], true),
            step("frontend-build", "npm", vec!["run", "build"], true),
            step("frontend-tests", "npm", vec!["run", "test:frontend"], true),
        ]),
        _ => Err(format!(
            "unknown report profile `{profile}`; choose core, native or frontend"
        )),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct GitState {
    head: Vec<u8>,
    status: Vec<u8>,
    diff: Vec<u8>,
}

fn git_state(root: &Path) -> Result<GitState, String> {
    let git = |args: &[&str]| -> Result<Vec<u8>, String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|e| format!("Git state unavailable: {e}"))?;
        if !output.status.success() {
            return Err("Git state command failed".into());
        }
        Ok(output.stdout)
    };
    Ok(GitState {
        head: git(&["rev-parse", "HEAD"])?,
        status: git(&["status", "--porcelain=v1", "--untracked-files=all"])?,
        diff: git(&["diff", "--binary", "HEAD", "--"])?,
    })
}

fn save_state(directory: &Path, label: &str, state: &GitState) -> Result<(), String> {
    for (suffix, bytes) in [
        ("head", &state.head),
        ("status", &state.status),
        ("diff", &state.diff),
    ] {
        fs::write(directory.join(format!("{label}.{suffix}")), bytes)
            .map_err(|e| format!("could not save Git state: {e}"))?;
    }
    Ok(())
}

fn fresh_directory(root: &Path) -> Result<PathBuf, String> {
    let parent = root.join("target/cansim/validation");
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    for sequence in 0..32 {
        let path = parent.join(format!("{stamp}-{}-{sequence}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("could not allocate a new validation directory".into())
}

#[derive(Clone)]
struct Row {
    status: &'static str,
    elapsed_ms: u128,
    exit: String,
}

fn receipt(directory: &Path, steps: &[Step], rows: &[Row], overall: &str) -> Result<(), String> {
    let mut text = format!(
        "overall\t{overall}\nnot-selected\tother profiles: not-run\nstep\tstatus\telapsed_ms\texit\tlog\tcommand\n"
    );
    for (step, row) in steps.iter().zip(rows) {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}.log\t{} {}\n",
            step.name,
            row.status,
            row.elapsed_ms,
            row.exit.replace(['\t', '\n', '\r'], " "),
            step.name,
            step.program,
            step.args.join(" ")
        ));
    }
    // If interrupted during replacement, a truncated receipt is not a final pass.
    fs::write(directory.join("receipt.tsv"), text).map_err(|e| e.to_string())
}

fn execute(root: &Path, step: &Step, log: File) -> Result<Option<i32>, String> {
    let stderr = log.try_clone().map_err(|e| e.to_string())?;
    let program = if cfg!(windows) && step.program == "npm" {
        "npm.cmd"
    } else {
        step.program
    };
    let mut command = Command::new(program);
    command
        .args(&step.args)
        .current_dir(if step.frontend {
            root.join("apps/cansim-desktop")
        } else {
            root.to_path_buf()
        })
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr));
    command
        .status()
        .map(|s| if s.success() { Some(0) } else { s.code() })
        .map_err(|e| format!("could not start {}: {e}", step.program))
}

fn run_steps(
    directory: &Path,
    steps: &[Step],
    mut executor: impl FnMut(&Step, File) -> Result<Option<i32>, String>,
) -> Result<bool, String> {
    let mut rows = vec![
        Row {
            status: "not-run",
            elapsed_ms: 0,
            exit: "-".into()
        };
        steps.len()
    ];
    receipt(directory, steps, &rows, "incomplete")?;
    for (index, step) in steps.iter().enumerate() {
        let log = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(format!("{}.log", step.name)))
            .map_err(|e| e.to_string())?;
        rows[index].status = "running";
        receipt(directory, steps, &rows, "incomplete")?;
        let started = Instant::now();
        let outcome = executor(step, log);
        let row = &mut rows[index];
        row.elapsed_ms = started.elapsed().as_millis();
        row.status = if matches!(outcome, Ok(Some(0))) {
            "passed"
        } else {
            "failed"
        };
        row.exit = match outcome {
            Ok(Some(code)) => code.to_string(),
            Ok(None) => "terminated-without-exit-code".into(),
            Err(error) => error,
        };
        let passed = row.status == "passed";
        println!(
            "{}: {} ({} ms); {}.log",
            step.name, row.status, row.elapsed_ms, step.name
        );
        receipt(directory, steps, &rows, "incomplete")?;
        if !passed {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn run(root: &Path, arguments: &[String]) -> Result<(), String> {
    let steps = plan(arguments)?;
    let before = git_state(root)?;
    let directory = fresh_directory(root)?;
    save_state(&directory, "before", &before)?;
    println!("Validation logs/receipt: {}", directory.display());
    let passed = run_steps(&directory, &steps, |step, log| execute(root, step, log))?;
    let after = git_state(root)?;
    save_state(&directory, "after", &after)?;
    finish(&directory, &before, &after, passed)
}

fn finish(
    directory: &Path,
    before: &GitState,
    after: &GitState,
    passed: bool,
) -> Result<(), String> {
    let stable = before == after;
    // Append final acceptance only after checks AND both Git samples exist.
    let mut file = OpenOptions::new()
        .append(true)
        .open(directory.join("receipt.tsv"))
        .map_err(|e| e.to_string())?;
    writeln!(
        file,
        "head\t{}\ndirty-before\t{}\ndirty-after\t{}\nsampled-git-state\t{}\nfinal\t{}",
        String::from_utf8_lossy(&before.head).trim(),
        !before.status.is_empty(),
        !after.status.is_empty(),
        if stable { "unchanged" } else { "changed" },
        if passed && stable { "passed" } else { "failed" }
    )
    .map_err(|e| e.to_string())?;
    if !stable {
        return Err(format!(
            "Git state changed; inspect {}",
            directory.display()
        ));
    }
    if !passed {
        return Err(format!(
            "validation failed; inspect {}",
            directory.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_keep_existing_gate_commands_and_reject_implicit_selection() {
        let core = plan(&["core".into()]).unwrap();
        assert_eq!(core.len(), 1);
        assert_eq!(core[0].program, "cargo");
        assert_eq!(core[0].args, ["xtask", "check"]);
        let native = plan(&["native".into()]).unwrap();
        assert_eq!(native.len(), 2);
        assert_eq!(
            native[0].args,
            ["test", "--locked", "-p", "cansim-desktop", "--offline"]
        );
        let frontend = plan(&["frontend".into()]).unwrap();
        assert_eq!(
            frontend.iter().map(|s| s.args.clone()).collect::<Vec<_>>(),
            [
                vec!["ci"],
                vec!["run", "build"],
                vec!["run", "test:frontend"]
            ]
        );
        assert!(plan(&[]).is_err());
        assert!(plan(&["hil".into()]).is_err());
        assert!(plan(&["core".into(), "native".into()]).is_err());
    }

    fn directory() -> PathBuf {
        fresh_directory(&std::env::temp_dir().join("cansim-report-tests")).unwrap()
    }

    #[test]
    fn failure_is_fail_fast_and_unstarted_steps_are_not_run() {
        for outcome in [Ok(Some(17)), Ok(None), Err("spawn failed".into())] {
            let directory = directory();
            let steps = plan(&["frontend".into()]).unwrap();
            let mut calls = 0;
            let passed = run_steps(&directory, &steps, |_, mut log| {
                calls += 1;
                let journal = fs::read_to_string(directory.join("receipt.tsv")).unwrap();
                assert!(journal.contains("frontend-install\trunning"));
                assert!(!journal.contains("final\tpassed"));
                writeln!(log, "retained child output").unwrap();
                outcome.clone()
            })
            .unwrap();
            assert!(!passed);
            assert_eq!(calls, 1);
            let receipt = fs::read_to_string(directory.join("receipt.tsv")).unwrap();
            assert!(receipt.contains("frontend-install\tfailed"));
            assert!(receipt.contains("frontend-build\tnot-run"));
            assert!(receipt.contains("frontend-tests\tnot-run"));
            assert!(!directory.join("frontend-build.log").exists());
            assert_eq!(
                fs::read_to_string(directory.join("frontend-install.log")).unwrap(),
                "retained child output\n"
            );
            fs::remove_dir_all(directory).unwrap();
        }
    }

    #[test]
    fn success_runs_each_step_once_and_does_not_claim_other_profiles() {
        let directory = directory();
        let steps = plan(&["native".into()]).unwrap();
        let mut names = Vec::new();
        assert!(
            run_steps(&directory, &steps, |step, _| {
                names.push(step.name);
                Ok(Some(0))
            })
            .unwrap()
        );
        assert_eq!(names, ["native-tests", "native-clippy"]);
        let receipt = fs::read_to_string(directory.join("receipt.tsv")).unwrap();
        assert_eq!(receipt.matches("\tpassed\t").count(), 2);
        assert!(receipt.contains("other profiles: not-run"));
        // No final pass yet: the caller must still sample Git after execution.
        assert!(!receipt.contains("final\tpassed"));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn real_child_output_and_spawn_failure_are_retained() {
        let directory = directory();
        let success = Step {
            name: "version",
            program: "cargo",
            args: vec!["--version"],
            frontend: false,
        };
        assert!(
            run_steps(&directory, &[success], |step, log| execute(
                &directory, step, log
            ))
            .unwrap()
        );
        assert!(
            fs::read_to_string(directory.join("version.log"))
                .unwrap()
                .contains("cargo ")
        );
        let failure = Step {
            name: "invalid",
            program: "rustc",
            args: vec!["--cansim-invalid-option"],
            frontend: false,
        };
        assert!(
            !run_steps(&directory, &[failure], |step, log| execute(
                &directory, step, log
            ))
            .unwrap()
        );
        assert!(
            !fs::read_to_string(directory.join("invalid.log"))
                .unwrap()
                .is_empty()
        );
        let missing = Step {
            name: "missing",
            program: "cansim-deliberately-missing-executable",
            args: vec![],
            frontend: false,
        };
        assert!(
            !run_steps(&directory, &[missing], |step, log| execute(
                &directory, step, log
            ))
            .unwrap()
        );
        assert!(
            fs::read_to_string(directory.join("receipt.tsv"))
                .unwrap()
                .contains("could not start")
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn git_samples_detect_head_dirty_status_and_tracked_content_changes() {
        let original = GitState {
            head: b"abc".to_vec(),
            status: b" M a".to_vec(),
            diff: b"old".to_vec(),
        };
        for changed in [
            GitState {
                head: b"def".to_vec(),
                status: original.status.clone(),
                diff: original.diff.clone(),
            },
            GitState {
                head: original.head.clone(),
                status: vec![],
                diff: original.diff.clone(),
            },
            GitState {
                head: original.head.clone(),
                status: original.status.clone(),
                diff: b"new".to_vec(),
            },
        ] {
            assert_ne!(original, changed);
        }
    }

    #[test]
    fn final_acceptance_requires_passed_commands_and_unchanged_samples() {
        let state = GitState {
            head: b"abc\n".to_vec(),
            status: vec![],
            diff: vec![],
        };
        let changed = GitState {
            head: state.head.clone(),
            status: b" M file".to_vec(),
            diff: b"changed".to_vec(),
        };
        for (passed, after, expected) in [
            (true, &state, true),
            (false, &state, false),
            (true, &changed, false),
        ] {
            let directory = directory();
            fs::write(directory.join("receipt.tsv"), "journal\tincomplete\n").unwrap();
            assert_eq!(finish(&directory, &state, after, passed).is_ok(), expected);
            let receipt = fs::read_to_string(directory.join("receipt.tsv")).unwrap();
            assert_eq!(receipt.ends_with("final\tpassed\n"), expected);
            if !expected {
                assert!(receipt.ends_with("final\tfailed\n"));
            }
            fs::remove_dir_all(directory).unwrap();
        }
    }
}
