use crate::model::DeploymentAction;
use anyhow::{anyhow, Result};
use std::process::Stdio;
use tokio::task;

pub struct DockerCli;

impl DockerCli {
    pub async fn run_action(
        &self,
        action: &DeploymentAction,
        image: Option<&str>,
        container_name: Option<&str>,
        env: Option<&std::collections::HashMap<String, String>>,
    ) -> Result<()> {
        // Run the blocking docker CLI in a blocking task to avoid tying up the async reactor
        let action = action.clone();
        let image = image.map(|s| s.to_string());
        let container_name = container_name.map(|s| s.to_string());
        let env = env.map(|m| m.clone());

        let res = task::spawn_blocking(move || {
            let mut cmd = std::process::Command::new("docker");
            match action {
                DeploymentAction::Start => {
                    cmd.arg("run").arg("-d");
                    if let Some(name) = container_name.as_deref() {
                        cmd.arg("--name").arg(name);
                    }
                    if let Some(envs) = &env {
                        for (k, v) in envs.iter() {
                            cmd.arg("-e");
                            cmd.arg(format!("{}={}", k, v));
                        }
                    }
                    if let Some(img) = image.as_deref() {
                        cmd.arg(img);
                    } else {
                        return Err(anyhow!("Start action requires image"));
                    }
                }
                DeploymentAction::Stop => {
                    if let Some(name) = container_name.as_deref() {
                        cmd.arg("stop").arg(name);
                    } else {
                        return Err(anyhow!("Stop action requires container_name"));
                    }
                }
                DeploymentAction::Restart => {
                    if let Some(name) = container_name.as_deref() {
                        cmd.arg("restart").arg(name);
                    } else {
                        return Err(anyhow!("Restart action requires container_name"));
                    }
                }
            }

            cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
            let output = cmd.output()?;
            if output.status.success() {
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                Err(anyhow!("docker command failed: {}", stderr))
            }
        })
        .await?;

        res
    }
}
