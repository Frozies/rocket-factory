use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;

#[test]
fn invalid_schema_generation_fails_and_no_files_created() {
    let dir = tempdir().unwrap();
    let out = dir.path().join("generated");

    let yaml = r#"
schema:
  name:
models:
"#;

    let schema_path = dir.path().join("bad_schema.yaml");
    fs::write(&schema_path, yaml).unwrap();

    let mut cmd = Command::cargo_bin("rocket-forge").unwrap();
    cmd.arg("generate")
        .arg("--schema")
        .arg(&schema_path)
        .arg("--out")
        .arg(&out);

    // Expect a failure exit code
    cmd.assert().failure();

    // Output directory should either not exist or be empty
    assert!(!out.exists() || fs::read_dir(&out).map(|mut it| it.next().is_none()).unwrap_or(true));
}

