use insta::assert_snapshot;

use crate::TestFiles;

/// `behavior.prepend_module_to_snapshot: false` in the config file drops the
/// module from snapshot filenames, and an explicit setting wins over it.
#[test]
fn test_prepend_module_to_snapshot_config() {
    let test_project = TestFiles::new()
        .add_cargo_toml("test_prepend_module_to_snapshot_config")
        .add_file(
            "insta.yaml",
            r#"
behavior:
  prepend_module_to_snapshot: false
"#
            .to_string(),
        )
        .add_file(
            "src/lib.rs",
            r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_from_config() {
        insta::assert_snapshot!("from config");
        insta::assert_snapshot!("named", "named");
    }

    #[test]
    fn test_other_settings() {
        insta::with_settings!({description => "unrelated setting"}, {
            insta::assert_snapshot!("other settings");
        });
    }

    #[test]
    fn test_explicit() {
        insta::with_settings!({prepend_module_to_snapshot => true}, {
            insta::assert_snapshot!("explicit");
        });
    }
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

    assert_snapshot!(test_project.file_tree_diff(), @"
    --- Original file tree
    +++ Updated file tree
    @@ -1,4 +1,10 @@
    +  Cargo.lock
       Cargo.toml
       insta.yaml
       src
         src/lib.rs
    +    src/snapshots
    +      src/snapshots/from_config.snap
    +      src/snapshots/named.snap
    +      src/snapshots/other_settings.snap
    +      src/snapshots/test_prepend_module_to_snapshot_config__tests__explicit.snap
    ");

    // The snapshots are found again, and all of them are referenced.
    let output = test_project
        .insta_cmd()
        .args(["test", "--check", "--unreferenced=reject"])
        .output()
        .unwrap();
    assert!(output.status.success());
}
