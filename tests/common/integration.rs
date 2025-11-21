use backoff::{ExponentialBackoff, future::retry};
use std::process::Command;
use uuid::Uuid;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

pub async fn wait_for_api_at(base: &str, timeout_secs: u64) -> Result<(), String> {
    let client = reqwest::Client::new();
    let backoff = ExponentialBackoff {
        max_elapsed_time: Some(Duration::from_secs(timeout_secs)),
        max_interval: Duration::from_secs(5),
        ..Default::default()
    };

    eprintln!("wait_for_api_at: polling {} for up to {}s", base, timeout_secs);
    retry(backoff, || async {
        match client.get(&format!("{}/health", base)).send().await {
            Ok(resp) if resp.status().is_success() => {
                eprintln!("wait_for_api_at: {} returned success", base);
                Ok(())
            }
            Ok(resp) => {
                eprintln!("wait_for_api_at: {} returned status {}", base, resp.status());
                Err(backoff::Error::transient("not ready"))
            }
            Err(err) => {
                eprintln!("wait_for_api_at: request error: {}", err);
                Err(backoff::Error::transient("request failed"))
            }
        }
    }).await.map_err(|e| format!("API at {} did not become ready in time: {}", base, e))
}

pub fn discover_api_port(project_name: &str) -> Result<String, String> {
    eprintln!("discover_api_port: probing project '{}' for api:8000", project_name);
    // Try `docker compose port api 8000` which returns host:port
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "port", "api", "8000"]);
    cmd.env("COMPOSE_PROJECT_NAME", project_name);
    let out = cmd.output().map_err(|e| format!("failed to spawn docker: {}", e))?;
    if !out.status.success() {
        eprintln!("discover_api_port: docker compose port failed, falling back to ps parsing: {}", String::from_utf8_lossy(&out.stderr));
        // Fallback: use `docker compose ps --format json` and look for the published port
        let mut ps_cmd = Command::new("docker");
        ps_cmd.args(["compose", "ps", "--format", "json"]);
        ps_cmd.env("COMPOSE_PROJECT_NAME", project_name);
        let ps_out = ps_cmd.output().map_err(|e| format!("docker compose port failed and fallback ps failed: {}", e))?;
        if !ps_out.status.success() {
            return Err(format!("docker compose port failed: {}", String::from_utf8_lossy(&out.stderr)));
        }
        let ps_json = String::from_utf8_lossy(&ps_out.stdout).to_string();
        // write ps_json to logs for debugging
        let dir = PathBuf::from(format!("target/integration-logs/{}", project_name));
        let _ = fs::create_dir_all(&dir);
        let ps_path = dir.join("ps.json");
        let _ = fs::write(&ps_path, &ps_json);
        eprintln!("discover_api_port: wrote ps.json to {} (len={})", ps_path.display(), ps_json.len());
        // crude search for port mapping "HostPort":"32768"
        let host_port = ps_json.split("HostPort").nth(1)
            .and_then(|s| s.split('"').nth(1))
            .ok_or_else(|| format!("failed to parse docker compose ps output: {}", ps_json))?;
        // also write port to a file
        let port_path = dir.join("port.txt");
        let _ = fs::write(&port_path, host_port.as_bytes());
        eprintln!("discover_api_port: parsed host port {} and wrote to {}", host_port, port_path.display());
        return Ok(host_port.to_string());
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    eprintln!("discover_api_port: docker compose port output: {}", s);
    let port = s.split(':').last().ok_or("failed parse port")?;
    Ok(port.to_string())
}

pub fn capture_logs(uid: &str) -> Result<PathBuf, String> {
    let dir = PathBuf::from(format!("target/integration-logs/{}", uid));
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create logs dir: {}", e))?;
    // capture docker compose logs for project
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "logs", "--no-color"]).env("COMPOSE_PROJECT_NAME", uid);
    let out = cmd.output().map_err(|e| format!("failed to run docker compose logs: {}", e))?;
    let logs = String::from_utf8_lossy(&out.stdout).to_string();
    let path = dir.join("compose.log");
    std::fs::write(&path, logs.as_bytes()).map_err(|e| format!("failed to write logs: {}", e))?;
    eprintln!("capture_logs: wrote compose logs to {} (len={})", path.display(), logs.len());

    // also capture `docker compose ps --format json` for extra context
    let mut ps_cmd = Command::new("docker");
    ps_cmd.args(["compose", "ps", "--format", "json"]).env("COMPOSE_PROJECT_NAME", uid);
    if let Ok(ps_out) = ps_cmd.output() {
        let ps_json = String::from_utf8_lossy(&ps_out.stdout).to_string();
        let ps_path = dir.join("ps.json");
        let _ = std::fs::write(&ps_path, ps_json.as_bytes());
        eprintln!("capture_logs: wrote ps.json to {}", ps_path.display());
    }

    Ok(path)
}
