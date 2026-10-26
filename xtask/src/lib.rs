#![forbid(unsafe_code)]

//! Portable local development tasks for the Cansim Rust core.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod report;

/// Runs one named local development task.
pub fn run(arguments: &[String]) -> Result<(), String> {
    let Some(command) = arguments.first() else {
        return Err(usage());
    };

    if command == "report" {
        return report::run(&workspace_root(), &arguments[1..]);
    }
    if arguments.len() != 1 {
        return Err(format!("expected one task name\n\n{}", usage()));
    }

    let workspace_root = workspace_root();

    match command.as_str() {
        "fmt" => run_cargo(&workspace_root, ["fmt", "--all", "--", "--check"]),
        "lint" => run_cargo(
            &workspace_root,
            [
                "clippy",
                "--locked",
                "--workspace",
                "--exclude",
                "cansim-desktop",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        "test" => run_workspace_tests(&workspace_root),
        "test-core" => run_core_tests(&workspace_root),
        "docs" => validate_workspace_markdown(&workspace_root),
        "check" => {
            run_cargo(&workspace_root, ["fmt", "--all", "--", "--check"])?;
            run_cargo(
                &workspace_root,
                [
                    "clippy",
                    "--locked",
                    "--workspace",
                    "--exclude",
                    "cansim-desktop",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                ],
            )?;
            run_workspace_tests(&workspace_root)?;
            validate_workspace_markdown(&workspace_root)
        }
        "help" | "--help" | "-h" => {
            println!("{}", usage());
            Ok(())
        }
        _ => Err(format!("unknown task `{command}`\n\n{}", usage())),
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is stored directly below the workspace root")
        .to_path_buf()
}

fn usage() -> String {
    [
        "usage: cargo xtask <task>",
        "",
        "tasks:",
        "  fmt        check Rust formatting",
        "  lint       run Clippy with warnings denied",
        "  test       run deterministic Rust tests",
        "  test-core  run the Cansim domain tests",
        "  docs       check Markdown whitespace and local-relative links",
        "  check      run fmt, lint, test, and docs",
        "  report <core|native|frontend>  run an explicit gate with local logs/receipt",
    ]
    .join("\n")
}

fn run_cargo<const N: usize>(workspace_root: &Path, arguments: [&str; N]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(arguments)
        .current_dir(workspace_root)
        .status()
        .map_err(|error| format!("could not start cargo: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo exited with {status}"))
    }
}

fn run_workspace_tests(workspace_root: &Path) -> Result<(), String> {
    run_cargo(
        workspace_root,
        [
            "test",
            "--locked",
            "--workspace",
            "--exclude",
            "cansim-desktop",
            "--all-targets",
        ],
    )?;
    run_cargo(
        workspace_root,
        [
            "test",
            "--locked",
            "--workspace",
            "--exclude",
            "cansim-desktop",
            "--doc",
        ],
    )
}

fn run_core_tests(workspace_root: &Path) -> Result<(), String> {
    run_cargo(
        workspace_root,
        ["test", "--locked", "-p", "cansim-core", "--all-targets"],
    )?;
    run_cargo(
        workspace_root,
        ["test", "--locked", "-p", "cansim-core", "--doc"],
    )
}

fn validate_workspace_markdown(workspace_root: &Path) -> Result<(), String> {
    let workspace_root = lexical_normalize(workspace_root);
    let mut markdown_files = vec![workspace_root.join("README.md")];
    for directory in [workspace_root.join("docs"), workspace_root.join("hil")] {
        collect_markdown_files(&workspace_root, &directory, &mut markdown_files)?;
    }
    markdown_files.sort();

    let issues = markdown_files
        .iter()
        .flat_map(|path| validate_markdown_file(&workspace_root, path))
        .collect::<Vec<_>>();

    if issues.is_empty() {
        println!(
            "docs: checked {} Markdown files for whitespace and local-relative links",
            markdown_files.len()
        );
        Ok(())
    } else {
        Err(format!(
            "Markdown validation failed:\n{}",
            issues.join("\n")
        ))
    }
}

fn collect_markdown_files(
    workspace_root: &Path,
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("could not read {}: {error}", directory.display()))?;
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("could not enumerate {}: {error}", directory.display()))?;
    paths.sort();

    for path in paths {
        if is_excluded_markdown_directory(workspace_root, &path) {
            continue;
        }
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("could not inspect {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "refusing to follow symlink while checking Markdown: {}",
                path.display()
            ));
        }
        if metadata.is_dir() {
            collect_markdown_files(workspace_root, &path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }

    Ok(())
}

/// Markdown validation covers source documentation, not generated output or
/// ignored local HIL SDK/build directories. Skipping their roots before
/// inspecting children also preserves the no-symlink-following rule for SDK
/// helper links.
fn is_excluded_markdown_directory(workspace_root: &Path, path: &Path) -> bool {
    let declared_roots = [
        workspace_root.join("docs/generated"),
        workspace_root.join("hil/.toolchains"),
        workspace_root.join("hil/firmware/.pio"),
        workspace_root.join("hil/firmware/build"),
        workspace_root.join("hil/firmware/rust-gateway/target"),
        workspace_root.join("hil/firmware/rust-gateway/.embuild"),
        workspace_root.join("hil/host/target"),
        workspace_root.join("hil/artifacts"),
    ];
    if declared_roots.iter().any(|excluded| path == excluded) {
        return true;
    }

    let h0_project = workspace_root.join("hil/firmware/bringup-pingpong");
    path.parent() == Some(h0_project.as_path())
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == "build" || name.starts_with("build-"))
}

fn validate_markdown_file(workspace_root: &Path, path: &Path) -> Vec<String> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) => return vec![format!("{}: could not read file: {error}", path.display())],
    };
    let mut issues = Vec::new();

    if !content.ends_with('\n') {
        issues.push(format!("{}: missing final newline", path.display()));
    }

    for (index, line) in content.lines().enumerate() {
        if line.ends_with(' ') || line.ends_with('\t') {
            issues.push(format!(
                "{}:{}: trailing whitespace",
                path.display(),
                index + 1
            ));
        }
    }

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    for target in markdown_link_targets(&content) {
        let relative_target = match local_relative_target(&target) {
            Ok(Some(relative_target)) => relative_target,
            Ok(None) => continue,
            Err(reason) => {
                issues.push(format!(
                    "{}: nonportable local link target `{target}`: {reason}",
                    path.display()
                ));
                continue;
            }
        };
        let resolved_target = lexical_normalize(&parent.join(relative_target));
        if !resolved_target.starts_with(workspace_root) {
            issues.push(format!(
                "{}: local link target escapes the workspace: `{target}`",
                path.display()
            ));
            continue;
        }
        if !resolved_target.exists() {
            issues.push(format!(
                "{}: missing local link target `{}`",
                path.display(),
                resolved_target.display()
            ));
        }
    }

    issues
}

fn markdown_link_targets(content: &str) -> Vec<String> {
    let content_without_code = without_code_regions(content);
    let content = content_without_code.as_str();
    let mut targets = Vec::new();
    let mut search_start = 0;

    while let Some(marker) = content[search_start..].find("](") {
        let target_start = search_start + marker + 2;
        let remaining = &content[target_start..];
        let (target, consumed) = if let Some(angle_target) = remaining.strip_prefix('<') {
            let Some(end) = angle_target.find('>') else {
                break;
            };
            (format!("<{}>", &angle_target[..end]), end + 2)
        } else {
            let Some(end) = remaining.find(')') else {
                break;
            };
            (remaining[..end].to_owned(), end + 1)
        };

        targets.push(target);
        search_start = target_start + consumed;
    }

    targets
}

fn without_code_regions(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let mut in_fenced_block = false;

    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fenced_block = !in_fenced_block;
            result.push('\n');
        } else if in_fenced_block {
            result.push('\n');
        } else {
            result.push_str(&without_inline_code(line));
        }
    }

    result
}

fn without_inline_code(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut in_inline_code = false;

    for character in line.chars() {
        if character == '`' {
            in_inline_code = !in_inline_code;
        } else if !in_inline_code {
            result.push(character);
        }
    }

    result
}

fn local_relative_target(target: &str) -> Result<Option<PathBuf>, String> {
    let target = target.trim();
    let (target, was_angle_wrapped) = match target
        .strip_prefix('<')
        .and_then(|value| value.strip_suffix('>'))
    {
        Some(target) => (target, true),
        None => (target, false),
    };
    let target = target.split('#').next().unwrap_or_default();
    let target = if was_angle_wrapped {
        target
    } else {
        target.split_whitespace().next().unwrap_or_default()
    };

    if target.is_empty() || target.starts_with('#') {
        return Ok(None);
    }

    if target.starts_with("file:") || target.starts_with("//") {
        return Err("absolute file paths and file URIs are not supported".to_owned());
    }
    if target.contains("://") || target.starts_with("mailto:") || target.starts_with("data:") {
        return Ok(None);
    }

    let path = PathBuf::from(target);
    if path.is_absolute() || looks_like_windows_absolute_path(target) {
        return Err("absolute paths are not portable".to_owned());
    }

    Ok(Some(path))
}

fn looks_like_windows_absolute_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            std::path::Component::RootDir => normalized.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::Normal(part) => normalized.push(part),
        }
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::{
        collect_markdown_files, local_relative_target, markdown_link_targets,
        validate_markdown_file,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMPORARY_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn extracts_inline_markdown_link_targets() {
        let content = concat!(
            "[local](../docs/guide.md#part) ",
            "[external](https://example.test/path) ",
            "[angle](<../docs/file with spaces.md>)"
        );

        assert_eq!(
            markdown_link_targets(content),
            vec![
                "../docs/guide.md#part",
                "https://example.test/path",
                "<../docs/file with spaces.md>",
            ]
        );
    }

    #[test]
    fn keeps_only_local_relative_file_targets() {
        assert_eq!(
            local_relative_target("../docs/guide.md#part").unwrap(),
            Some(PathBuf::from("../docs/guide.md"))
        );
        assert_eq!(
            local_relative_target("<../docs/file with spaces.md>").unwrap(),
            Some(PathBuf::from("../docs/file with spaces.md"))
        );
        assert_eq!(local_relative_target("#heading").unwrap(), None);
        assert_eq!(
            local_relative_target("https://example.test/path").unwrap(),
            None
        );
        assert_eq!(
            local_relative_target("mailto:team@example.test").unwrap(),
            None
        );
        assert!(local_relative_target("file:///tmp/example.md").is_err());
        assert!(local_relative_target("C:\\example\\guide.md").is_err());
    }

    #[test]
    fn ignores_links_in_inline_and_fenced_code() {
        let content = concat!(
            "[real](guide.md) ` [inline](not-a-link.md) `\n",
            "```text\n",
            "[fenced](not-a-link.md)\n",
            "```\n"
        );

        assert_eq!(markdown_link_targets(content), vec!["guide.md"]);
    }

    #[test]
    fn reports_missing_local_links_and_trailing_whitespace() {
        let directory = temporary_directory("invalid");
        let markdown_file = directory.join("README.md");
        fs::write(&markdown_file, "[missing](does-not-exist.md) \n")
            .expect("test Markdown file can be written");

        let issues = validate_markdown_file(&directory, &markdown_file);

        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("trailing whitespace"))
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("missing local link target"))
        );
        fs::remove_dir_all(directory).expect("test directory can be removed");
    }

    #[test]
    fn accepts_existing_local_links_with_anchors() {
        let directory = temporary_directory("valid");
        let target = directory.join("guide.md");
        let markdown_file = directory.join("README.md");
        fs::write(&target, "# Guide\n").expect("target Markdown file can be written");
        fs::write(&markdown_file, "[guide](guide.md#section)\n")
            .expect("test Markdown file can be written");

        assert!(validate_markdown_file(&directory, &markdown_file).is_empty());
        fs::remove_dir_all(directory).expect("test directory can be removed");
    }

    #[test]
    fn reports_a_link_that_escapes_the_workspace() {
        let directory = temporary_directory("escaping");
        let documentation_directory = directory.join("docs");
        fs::create_dir(&documentation_directory).expect("docs directory can be created");
        let markdown_file = documentation_directory.join("README.md");
        fs::write(&markdown_file, "[outside](../../outside.md)\n")
            .expect("test Markdown file can be written");

        let issues = validate_markdown_file(&directory, &markdown_file);

        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("escapes the workspace"))
        );
        fs::remove_dir_all(directory).expect("test directory can be removed");
    }

    #[test]
    fn ignores_project_local_hil_toolchains_when_collecting_markdown() {
        let directory = temporary_directory("local-toolchain");
        let hil_directory = directory.join("hil");
        let documentation_directory = hil_directory.join("docs");
        let local_toolchain_directory = hil_directory.join(".toolchains");
        fs::create_dir_all(&documentation_directory)
            .expect("HIL documentation directory can be created");
        fs::create_dir_all(&local_toolchain_directory)
            .expect("local toolchain directory can be created");

        let documentation_file = documentation_directory.join("README.md");
        let local_toolchain_markdown = local_toolchain_directory.join("README.md");
        fs::write(&documentation_file, "# HIL docs\n")
            .expect("HIL documentation file can be written");
        fs::write(&local_toolchain_markdown, "# Third-party SDK material\n")
            .expect("local toolchain Markdown can be written");

        let mut files = Vec::new();
        collect_markdown_files(&directory, &hil_directory, &mut files)
            .expect("Markdown collection can complete");

        assert_eq!(files, vec![documentation_file]);
        fs::remove_dir_all(directory).expect("test directory can be removed");
    }

    #[test]
    fn ignores_named_h0_build_directories_when_collecting_markdown() {
        let directory = temporary_directory("h0-build-output");
        let hil_directory = directory.join("hil");
        let documentation_directory = hil_directory.join("docs");
        let h0_build_directory = hil_directory
            .join("firmware")
            .join("bringup-pingpong")
            .join("build-physical-ping");
        fs::create_dir_all(&documentation_directory)
            .expect("HIL documentation directory can be created");
        fs::create_dir_all(&h0_build_directory).expect("H0 build directory can be created");

        let documentation_file = documentation_directory.join("README.md");
        let build_markdown = h0_build_directory.join("README.md");
        fs::write(&documentation_file, "# HIL docs\n")
            .expect("HIL documentation file can be written");
        fs::write(&build_markdown, "# Generated build notes\n")
            .expect("generated Markdown file can be written");

        let mut files = Vec::new();
        collect_markdown_files(&directory, &hil_directory, &mut files)
            .expect("Markdown collection can complete");

        assert_eq!(files, vec![documentation_file]);
        fs::remove_dir_all(directory).expect("test directory can be removed");
    }

    #[test]
    fn rust_gateway_sources_are_checked_but_sdk_outputs_are_not() {
        let directory = temporary_directory("rust-gateway-build-output");
        let project = directory.join("hil/firmware/rust-gateway");
        fs::create_dir_all(project.join("target")).unwrap();
        fs::create_dir_all(project.join(".embuild")).unwrap();
        fs::write(project.join("README.md"), "# Source guide\n").unwrap();
        fs::write(project.join("target/README.md"), "# Generated\n").unwrap();
        fs::write(project.join(".embuild/README.md"), "# Third party\n").unwrap();
        let mut files = Vec::new();
        collect_markdown_files(&directory, &project, &mut files).unwrap();
        assert_eq!(files, vec![project.join("README.md")]);
        fs::remove_dir_all(directory).unwrap();
    }

    fn temporary_directory(name: &str) -> PathBuf {
        for _ in 0..16 {
            let sequence = NEXT_TEMPORARY_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let directory = std::env::temp_dir().join(format!(
                "cansim-xtask-{name}-{}-{sequence}",
                std::process::id()
            ));
            match fs::create_dir(&directory) {
                Ok(()) => return directory,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!(
                    "test directory can be created at {}: {error}",
                    directory.display()
                ),
            }
        }

        panic!("unique test directory can be created after 16 attempts");
    }
}
