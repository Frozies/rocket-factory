use rocket::local::asynchronous::Client;
use rocket::http::{Status, ContentType};
use serde_json::json;
use std::io::Cursor;

#[rocket::async_test]
async fn test_generate_success() {
    let config = rocket_factory::api::GeneratorConfig { max_body_bytes: 1_000_000, max_resources: 100 };
    let rocket = rocket::build().manage(config).mount("/generator", rocket_factory::api::generator_routes());
    let client = Client::untracked(rocket).await.expect("valid rocket");

    // Minimal valid schema
    let yaml = r#"
schema:
  name: TestService
models:
  Foo:
    table: foos
    fields:
      id: uuid primary key
"#;
    let body = json!({ "schema_yaml": yaml });
    let resp = client.post("/generator/")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch().await;

    assert_eq!(resp.status(), Status::Ok);
    let ct = resp.content_type().expect("content type");
    assert_eq!(ct.top(), "application");
    assert_eq!(ct.sub(), "zip");

    let bytes = resp.into_bytes().await.expect("body bytes");
    // Try to read as zip
    let reader = Cursor::new(bytes);
    let mut zip = zip::ZipArchive::new(reader).expect("valid zip");
    // Expect at least one file like Cargo.toml or src/main.rs
    assert!(zip.len() >= 1);
}

#[rocket::async_test]
async fn test_oversized_body() {
    let config = rocket_factory::api::GeneratorConfig { max_body_bytes: 10, max_resources: 100 };
    let rocket = rocket::build().manage(config).mount("/generator", rocket_factory::api::generator_routes());
    let client = Client::untracked(rocket).await.expect("valid rocket");

    let large = "x".repeat(100);
    let body = json!({ "schema_yaml": large });
    let resp = client.post("/generator/")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch().await;

    assert_eq!(resp.status(), Status::PayloadTooLarge);
}

#[rocket::async_test]
async fn test_invalid_schema() {
    let config = rocket_factory::api::GeneratorConfig { max_body_bytes: 1_000_000, max_resources: 100 };
    let rocket = rocket::build().manage(config).mount("/generator", rocket_factory::api::generator_routes());
    let client = Client::untracked(rocket).await.expect("valid rocket");

    let yaml = "not a yaml: [";
    let body = json!({ "schema_yaml": yaml });
    let resp = client.post("/generator/")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch().await;

    assert_eq!(resp.status(), Status::BadRequest);
}
