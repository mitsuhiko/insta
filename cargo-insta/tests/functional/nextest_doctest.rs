use std::process::Stdio;

use crate::TestFiles;

fn nextest_available() -> bool {
    std::process::Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Test that nextest with doctests shows a warning
#[test]
fn test_nextest_doctest_warning() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_doctest_warning")
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_nextest_doctest_warning::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with nextest and capture stderr to check for warning
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--accept"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "warning: insta won't run a separate doctest process when using nextest in the future"
        ),
        "Expected warning message not found in stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("Pass `--disable-nextest-doctest` (or `--dnd`) to update to this behavior now and silence this warning"),
        "Expected flag suggestion not found in stderr:\n{stderr}"
    );
}

/// Test that nextest with --disable-nextest-doctest flag doesn't show warning
#[test]
fn test_nextest_doctest_flag_no_warning() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_doctest_flag")
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_nextest_doctest_flag::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with nextest and the flag, capture stderr to verify no warning
    let output = test_project
        .insta_cmd()
        .args([
            "test",
            "--test-runner",
            "nextest",
            "--disable-nextest-doctest",
            "--accept",
        ])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "Warning message should not appear when flag is used:\n{stderr}"
    );
}

/// Test that no warning appears when there are no doctests
#[test]
fn test_nextest_no_doctests_no_warning() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_no_doctests")
        .add_file(
            "src/lib.rs",
            r#"
// No doctests here
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with nextest when there are no doctests
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--accept"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "Warning should not appear when there are no doctests:\n{stderr}"
    );
}

/// Test that cargo-test doesn't show the warning even with doctests
#[test]
fn test_cargo_test_no_warning() {
    let test_project = TestFiles::new()
        .add_cargo_toml("test_cargo_test_no_warning")
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_cargo_test_no_warning::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with cargo-test (should not show warning)
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "cargo-test", "--accept"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "Warning should not appear with cargo-test runner:\n{stderr}"
    );
}

/// Test that nextest with --dnd alias doesn't show warning
#[test]
fn test_nextest_doctest_dnd_alias_no_warning() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_doctest_dnd_alias")
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_nextest_doctest_dnd_alias::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with nextest and the --dnd alias, capture stderr to verify no warning
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--dnd", "--accept"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "Warning message should not appear when --dnd alias is used:\n{stderr}"
    );
}

/// Test that nextest with config file option doesn't show warning
#[test]
fn test_nextest_doctest_config_no_warning() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_doctest_config")
        .add_file(
            "insta.yaml",
            r#"
test:
  disable_nextest_doctest: true
"#
            .to_string(),
        )
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_nextest_doctest_config::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    // Run with nextest - config should suppress warning
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--accept"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "Warning message should not appear when config is set:\n{stderr}"
    );
}

/// Test that `--all-targets` with nextest doesn't run a separate doctest
/// process. Like `cargo test --all-targets`, it doesn't include doctests, and
/// `cargo test --doc --all-targets` fails with "Can't mix --doc with other
/// target selecting options". See https://github.com/mitsuhiko/insta/issues/460
#[test]
fn test_nextest_all_targets_skips_doctests() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_all_targets_skips_doctests")
        .add_file(
            "src/lib.rs",
            r#"
/// This is a function with a doctest
///
/// ```
/// assert_eq!(test_nextest_all_targets_skips_doctests::add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    let output = test_project
        .insta_cmd()
        .args([
            "test",
            "--test-runner",
            "nextest",
            "--all-targets",
            "--accept",
        ])
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(
        !stderr.contains("warning: insta won't run a separate doctest process"),
        "No doctest run should happen with --all-targets:\n{stderr}"
    );
}

/// Test that legacy format deprecation warnings are visible when running with nextest.
///
/// Nextest suppresses stdout/stderr from passing tests by default. To ensure
/// deprecation warnings are visible, cargo-insta collects warnings via
/// `INSTA_WARNINGS_FILE` and displays them after tests complete.
#[test]
fn test_nextest_legacy_format_warning_visible() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }

    // Create a project with a legacy format inline snapshot (single-line content
    // stored in multiline format). This triggers the "existing value is in a
    // legacy format" warning.
    let test_project = TestFiles::new()
        .add_cargo_toml("test_nextest_legacy_warning")
        .add_file(
            "src/lib.rs",
            r#####"
#[test]
fn test_legacy_format() {
    insta::assert_snapshot!(get_value(), @r"
    single line content
    ");
}

fn get_value() -> &'static str {
    "single line content"
}
"#####
                .to_string(),
        )
        .create_project();

    // Run with nextest and capture both stdout and stderr.
    // cargo-insta now collects warnings via INSTA_WARNINGS_FILE and displays
    // them after tests complete, so we don't need NEXTEST_SUCCESS_OUTPUT.
    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--check", "--dnd"])
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .output()
        .unwrap();

    // Test should pass (legacy format still matches)
    assert!(
        output.status.success(),
        "Test should pass with legacy format. Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // The legacy format warning should be visible in the output
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{stderr}\n{stdout}");

    assert!(
        combined.contains("existing value is in a legacy format"),
        "Legacy format warning not found in nextest output.\n\
         Stderr:\n{stderr}\n\nStdout:\n{stdout}"
    );
}

/// The separate doctest run records the snapshots it uses, so
/// `--unreferenced=delete` keeps them.
#[test]
fn test_nextest_unreferenced_delete_keeps_doctest_snapshots() {
    if !nextest_available() {
        eprintln!("Skipping test: cargo-nextest not installed");
        return;
    }
    let test_project = TestFiles::new()
        .add_file(
            "Cargo.toml",
            r#"
[package]
name = "test_nextest_doctest_unreferenced"
version = "0.1.0"
edition = "2021"

[dependencies]
insta = { path = '$PROJECT_PATH' }
"#
            .to_string(),
        )
        .add_file(
            "src/lib.rs",
            r#"
/// ```
/// insta::assert_snapshot!("from_doctest", "value");
/// ```
pub fn documented() {}

#[test]
fn test_simple() {
    insta::assert_snapshot!("test_value", @"test_value");
}
"#
            .to_string(),
        )
        .create_project();

    let output = test_project
        .insta_cmd()
        .args(["test", "--accept"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let snapshot = test_project
        .workspace_dir
        .join("src/snapshots/doctest_lib_rs__from_doctest.snap");
    assert!(snapshot.exists());

    let output = test_project
        .insta_cmd()
        .args(["test", "--test-runner", "nextest", "--unreferenced=delete"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(snapshot.exists(), "the doctest snapshot was deleted");
}
