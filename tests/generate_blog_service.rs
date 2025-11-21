use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn generate_blog_service_creates_files() {
    let dir = tempdir().unwrap();
    let out = dir.path().join("generated");

    let yaml = r#"
schema:
  name: BlogService
models:
  User:
    table: users
    fields:
      id: uuid primary key
      email: string not_null unique
      created_at: datetime

  Post:
    table: posts
    fields:
      id: uuid primary key
      user_id: uuid references User.id
      title: string not_null
      body: text
      created_at: datetime
"#;

    let schema_path = dir.path().join("schema.yaml");
    fs::write(&schema_path, yaml).unwrap();

    // Run the binary
    let mut cmd = Command::cargo_bin("rocket-forge").unwrap();
    cmd.arg("generate")
        .arg("--schema")
        .arg(&schema_path)
        .arg("--out")
        .arg(&out);

    cmd.assert().success();

    // Check files
    let expected = vec![
        "Cargo.toml",
        "src/main.rs",
        "src/db.rs",
        "src/models.rs",
        "src/routes/mod.rs",
        "src/routes/user.rs",
        "src/routes/post.rs",
    ];

    for e in expected {
        let p = out.join(e);
        assert!(p.exists(), "Expected file {} to exist", p.display());
    }

    // Spot checks
    let models = fs::read_to_string(out.join("src/models.rs")).unwrap();
    assert!(models.contains("pub struct User"));
    assert!(models.contains("pub struct Post"));

    let user_route = fs::read_to_string(out.join("src/routes/user.rs")).unwrap();
    assert!(user_route.contains("#[get(\"/users\")]") || user_route.contains("/users"));

    let post_route = fs::read_to_string(out.join("src/routes/post.rs")).unwrap();
    assert!(post_route.contains("#[get(\"/posts\")]") || post_route.contains("/posts"));
}

