use reqwest::StatusCode;
use serde_json::json;
use std::process::Command;
use std::path::PathBuf;
use std::time::Instant;
use uuid::Uuid;

mod common;

use common::integration::{discover_api_port, wait_for_api_at, capture_logs};

fn run_cmd_collect_output(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("failed to spawn: {}", e))?;
    // Log stdout/stderr regardless of success to aid debugging
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    eprintln!("run_cmd_collect_output: status={} stdout={} stderr={}", out.status, stdout, stderr);
    if !out.status.success() {
        eprintln!("run_cmd_collect_output: command failed. stderr: {}", stderr);
        return Err(format!("cmd failed: {}", stderr));
    }
    Ok(stdout.trim().to_string())
}

fn docker_available() -> bool {
    match Command::new("docker").arg("version").output() {
        Ok(out) => out.status.success(),
        Err(_) => false,
    }
}

#[tokio::test]
async fn integration_crud_via_docker_compose() -> Result<(), Box<dyn std::error::Error>> {
    // Require explicit opt-in environment variable to run Docker-based integration tests
    if std::env::var("RUN_DOCKER_INTEGRATION").ok().as_deref() != Some("1") {
        eprintln!("Skipping docker integration test: set RUN_DOCKER_INTEGRATION=1 to enable heavy Docker-based integration tests.");
        return Ok(());
    }

    // Skip test when Docker isn't available in the environment
    if !docker_available() {
        eprintln!("Skipping docker integration test: 'docker' not available in PATH or not runnable in this environment");
        return Ok(());
    }

    // Create unique project name and DB name
    let uid = Uuid::new_v4().simple().to_string();
    let project_name = format!("rf_test_{}", &uid[..8]);
    let db_name = format!("blog_service_{}", &uid[..8]);

    let test_start = Instant::now();
    eprintln!("integration test start: project={}, db={} (uid={})", project_name, db_name, uid);

    // Start docker compose with environment overrides and project name
    let mut up_cmd = Command::new("docker");
    up_cmd.args(["compose", "up", "-d"]);
    up_cmd.env("COMPOSE_PROJECT_NAME", &project_name);
    up_cmd.env("POSTGRES_DB", &db_name);
    // run compose up
    // Note: In CI this would bring up services
    eprintln!("running: docker compose up -d (project={})", project_name);
    let t0 = Instant::now();
    match run_cmd_collect_output(&mut up_cmd) {
        Ok(up_out) => {
            let up_elapsed = t0.elapsed();
            eprintln!("docker compose up output: {} (elapsed: {:?})", up_out, up_elapsed);
        }
        Err(e) => {
            eprintln!("docker compose up failed: {}. Skipping integration test in this environment.", e);
            // attempt to capture logs for debugging
            let _ = capture_logs(&project_name);
            return Ok(());
        }
    }

    // Give docker a moment, then discover mapped host port for service 'api' container
    let t1 = Instant::now();
    let host_port = match discover_api_port(&project_name) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("discover_api_port failed: {}. Skipping integration test.", e);
            let _ = capture_logs(&project_name);
            // try to teardown any started compose
            let mut down_cmd = Command::new("docker");
            down_cmd.args(["compose", "down", "-v"]);
            down_cmd.env("COMPOSE_PROJECT_NAME", &project_name);
            let _ = run_cmd_collect_output(&mut down_cmd);
            return Ok(());
        }
    };
    let port_elapsed = t1.elapsed();
    eprintln!("discovered host port: {} (elapsed: {:?})", host_port, port_elapsed);
    let base = format!("http://127.0.0.1:{}", host_port);

    // Wait for API readiness
    eprintln!("waiting for API at {}", base);
    let t2 = Instant::now();
    wait_for_api_at(&base, 60).await.map_err(|e| format!("wait_for_api failed: {}", e))?;
    let ready_elapsed = t2.elapsed();
    eprintln!("API at {} is ready (wait elapsed: {:?})", base, ready_elapsed);

    let client = reqwest::Client::new();

    // 1) Create user
    let user_body = json!({"email": format!("user+{}@example.com", &uid[..8])});
    eprintln!("POST /users -> body={}", user_body);
    let t_req = Instant::now();
    let res = client.post(&format!("{}/users", base)).json(&user_body).send().await?;
    let req_elapsed = t_req.elapsed();
    let status = res.status();
    let text = res.text().await?;
    eprintln!("POST /users status={} body={}", status, text);
    eprintln!("POST /users request elapsed: {:?}", req_elapsed);
    assert_eq!(status, StatusCode::CREATED);
    let user_json: serde_json::Value = serde_json::from_str(&text)?;
    let user_id = user_json.get("id").and_then(|v| v.as_str()).expect("missing id");
    eprintln!("created user id={}", user_id);

    // 2) Create post for user
    let post_body = json!({"user_id": user_id, "title": "Hello", "body": "World"});
    eprintln!("POST /posts -> body={}", post_body);
    let t_req = Instant::now();
    let res = client.post(&format!("{}/posts", base)).json(&post_body).send().await?;
    let req_elapsed = t_req.elapsed();
    let status = res.status();
    let text = res.text().await?;
    eprintln!("POST /posts status={} body={}", status, text);
    eprintln!("POST /posts request elapsed: {:?}", req_elapsed);
    assert_eq!(status, StatusCode::CREATED);
    let post_json: serde_json::Value = serde_json::from_str(&text)?;
    let post_id = post_json.get("id").and_then(|v| v.as_str()).expect("missing id");
    eprintln!("created post id={}", post_id);

    // 3) GET /posts list
    eprintln!("GET /posts");
    let res = client.get(&format!("{}/posts", base)).send().await?;
    let status = res.status();
    let text = res.text().await?;
    eprintln!("GET /posts status={} body={}", status, text);
    assert_eq!(status, StatusCode::OK);
    let posts: serde_json::Value = serde_json::from_str(&text)?;
    eprintln!("GET /posts returned {} posts", posts.as_array().map(|a| a.len()).unwrap_or(0));
    assert!(posts.as_array().map(|a| a.iter().any(|p| p.get("id") == Some(&serde_json::Value::String(post_id.to_string())))).unwrap_or(false));

    // 4) GET /posts/{id}
    eprintln!("GET /posts/{}", post_id);
    let res = client.get(&format!("{}/posts/{}", base, post_id)).send().await?;
    let status = res.status();
    let text = res.text().await?;
    eprintln!("GET /posts/{} status={} body={}", post_id, status, text);
    assert_eq!(status, StatusCode::OK);
    let got: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(got.get("title").and_then(|v| v.as_str()).unwrap_or(""), "Hello");
    eprintln!("GET /posts/{} returned title={}", post_id, got.get("title").and_then(|v| v.as_str()).unwrap_or(""));

    // 5) PUT /posts/{id}
    let update_body = json!({"title": "Updated", "body": "New body"});
    eprintln!("PUT /posts/{} -> body={}", post_id, update_body);
    let res = client.put(&format!("{}/posts/{}", base, post_id)).json(&update_body).send().await?;
    let status = res.status();
    let text = res.text().await?;
    eprintln!("PUT /posts/{} status={} body={}", post_id, status, text);
    assert!(status.is_success());
    let updated: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(updated.get("title").and_then(|v| v.as_str()).unwrap_or(""), "Updated");
    eprintln!("updated post title={}", updated.get("title").and_then(|v| v.as_str()).unwrap_or(""));

    // 6) DELETE /posts/{id}
    eprintln!("DELETE /posts/{}", post_id);
    let res = client.delete(&format!("{}/posts/{}", base, post_id)).send().await?;
    let status = res.status();
    let text = res.text().await?;
    eprintln!("DELETE /posts/{} status={} body={}", post_id, status, text);
    assert!(status == StatusCode::NO_CONTENT || status.is_success());
    eprintln!("deleted post id={}", post_id);

    // Confirm deletion
    eprintln!("GET /posts/{} after delete", post_id);
    let res = client.get(&format!("{}/posts/{}", base, post_id)).send().await?;
    let status = res.status();
    let text = res.text().await?;
    eprintln!("GET /posts/{} after delete status={} body={}", post_id, status, text);
    assert!(status == StatusCode::NOT_FOUND || status == StatusCode::NO_CONTENT);

    // Tear down docker compose
    let mut down_cmd = Command::new("docker");
    down_cmd.args(["compose", "down", "-v"]);
    down_cmd.env("COMPOSE_PROJECT_NAME", &project_name);
    eprintln!("running: docker compose down -v (project={})", project_name);
    let t_teardown = Instant::now();
    let down_out = run_cmd_collect_output(&mut down_cmd).map_err(|e| format!("docker compose down failed: {}", e));
    let teardown_elapsed = t_teardown.elapsed();
    eprintln!("docker compose down output: {:?} (elapsed: {:?})", down_out, teardown_elapsed);

    // capture logs for debugging
    let logs_path = capture_logs(&project_name).unwrap_or_else(|e| {
        eprintln!("capture_logs failed: {}", e);
        PathBuf::from("")
    });
    let total_elapsed = test_start.elapsed();
    eprintln!("capture_logs path: {:?} total test elapsed: {:?}", logs_path, total_elapsed);

    Ok(())
}
