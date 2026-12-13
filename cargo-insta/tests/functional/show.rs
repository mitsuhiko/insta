use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::TestFiles;

fn snapshot(value: &str) -> String {
    format!("---\nsource: src/lib.rs\n---\n{value}\n")
}

fn diff(cmd: &mut Command, path: impl AsRef<Path>, exit_code: i32) -> String {
    let output = cmd
        .args(["show", "--diff", "--color", "never"])
        .arg(path.as_ref())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(exit_code), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn test_show_diff_single_file() {
    let project = TestFiles::new()
        .add_cargo_toml("show_diff_single")
        .add_file("src/lib.rs", String::new())
        .add_file("a/item.snap", snapshot("before"))
        .add_file("a/item.snap.new", snapshot("after"))
        .add_file("b/item.snap.new", snapshot("unrelated"))
        // A review scan would remove this obsolete inline batch.
        .add_file("src/.gone.rs.pending-snap", String::new())
        .create_project();

    let output = diff(&mut project.insta_cmd(), "a/item.snap", 0);
    assert_eq!(output, diff(&mut project.insta_cmd(), "a/item.snap.new", 0));
    assert!(output.contains("│-before"), "{output}");
    assert!(output.contains("│+after"), "{output}");
    assert!(!output.contains("unrelated"));
    assert_eq!(project.file_tree_diff(), "");
    assert_eq!(project.diff("a/item.snap"), "");
    assert_eq!(project.diff("a/item.snap.new"), "");
}

#[test]
fn test_show_diff_from_subdirectory() {
    let project = TestFiles::new()
        .add_cargo_toml("show_diff_subdir")
        .add_file("src/lib.rs", String::new())
        .add_file("src/snapshots/file.snap", snapshot("accepted"))
        .add_file("src/snapshots/file.snap.new", snapshot("stale"))
        .create_project();
    let root = &project.workspace_dir;
    let subdir = root.join("subdir");
    fs::create_dir(&subdir).unwrap();
    let external = tempfile::tempdir().unwrap();
    let pending_dir = external.path();
    let pending = pending_dir.join("src/snapshots/file.snap.new");
    fs::create_dir_all(pending.parent().unwrap()).unwrap();
    fs::write(&pending, snapshot("configured")).unwrap();

    // Only the workspace has a subdir. Joining subdir/../src to the pending
    // root without resolving .. first would miss the configured snapshot.
    let show = |path: &Path, code| {
        diff(
            project
                .insta_cmd()
                .current_dir(&subdir)
                .env("INSTA_PENDING_DIR", pending_dir),
            path,
            code,
        )
    };
    let relative = Path::new("../src/snapshots/file.snap");
    let output = show(relative, 0);
    assert!(output.contains("│-accepted"), "{output}");
    assert!(output.contains("│+configured"), "{output}");
    assert!(!output.contains("stale"));
    assert_eq!(output, show(&root.join("src/snapshots/file.snap"), 0));
    assert_eq!(output, show(&pending, 0));
    assert_eq!(output, show(Path::new("../src/snapshots/file.snap.new"), 0));

    fs::remove_file(&pending).unwrap();
    let error = show(relative, 1);
    assert!(error.contains("no pending snapshot"), "{error}");
    assert!(error.contains("file.snap.new"), "{error}");
    assert!(!error.contains("stale"));
}

#[test]
fn test_show_diff_pending_parent() {
    let project = TestFiles::new()
        .add_file("workspace/Cargo.toml", "[workspace]\n".into())
        .add_file("workspace/item.snap", snapshot("accepted"))
        .add_file("workspace/item.snap.new", snapshot("stale"))
        .add_file("item.snap.new", snapshot("configured"))
        .create_project();

    for path in ["item.snap.new", "../item.snap.new"] {
        let output = diff(
            project
                .insta_cmd()
                .current_dir(project.workspace_dir.join("workspace"))
                .env("INSTA_PENDING_DIR", ".."),
            path,
            0,
        );
        assert!(output.contains("│-accepted"), "{output}");
        assert!(output.contains("│+configured"), "{output}");
    }
}

#[test]
fn test_show_diff_new_snapshot() {
    let project = TestFiles::new()
        .add_cargo_toml("show_diff_new")
        .add_file("src/lib.rs", String::new())
        .add_file("pending/src/snapshots/new.snap.new", snapshot("first"))
        .create_project();

    for path in [
        "src/snapshots/new.snap",
        "pending/src/snapshots/new.snap.new",
    ] {
        let output = diff(
            project.insta_cmd().env("INSTA_PENDING_DIR", "pending"),
            path,
            0,
        );
        assert!(output.contains("│+first"), "{output}");
        assert!(!output.contains("-old snapshot"), "{output}");
    }
    assert_eq!(project.file_tree_diff(), "");
}

#[test]
fn test_show_without_pending_snapshot() {
    let project = TestFiles::new()
        .add_cargo_toml("show_without_pending")
        .add_file("src/lib.rs", String::new())
        .add_file("saved.snap", snapshot("original"))
        .create_project();

    let error = diff(&mut project.insta_cmd(), "saved.snap", 1);
    assert!(error.contains("no pending snapshot"), "{error}");
    assert!(error.contains("saved.snap.new"), "{error}");

    let output = project
        .insta_cmd()
        .args(["show", "saved.snap"])
        .stdout(Stdio::piped())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Snapshot Contents:"));
    assert!(stdout.contains("original"));
}

#[test]
fn test_show_diff_binary_paths() {
    let binary = "---\nsource: src/lib.rs\nsnapshot_kind: binary\nextension: bin\n---\n";
    let project = TestFiles::new()
        .add_cargo_toml("show_diff_binary")
        .add_file("src/lib.rs", String::new())
        .add_file("image.snap", binary.to_string())
        .add_file("image.snap.bin", "old".to_string())
        .add_file("pending/image.snap.new", binary.to_string())
        .add_file("pending/image.snap.new.bin", "new".to_string())
        .create_project();

    let output = diff(
        project.insta_cmd().env("INSTA_PENDING_DIR", "pending"),
        "image.snap",
        0,
    );
    let output = output.replace('\\', "/");
    assert!(output.contains("/image.snap.bin"), "{output}");
    assert!(output.contains("/pending/image.snap.new.bin"), "{output}");
}
