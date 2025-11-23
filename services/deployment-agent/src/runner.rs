use crate::db;
use crate::docker::DockerCli;
use crate::model::DeploymentJob;
use anyhow::Result;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info};

pub async fn run_agent() -> Result<()> {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is required");
    let poll_interval: u64 = std::env::var("POLL_INTERVAL_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let max_retries_env: i32 = std::env::var("MAX_RETRIES").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let backoff_base_seconds: u64 = std::env::var("BACKOFF_BASE_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(2);

    let pool = db::connect(&database_url).await?;
    let docker = DockerCli;

    loop {
        if let Some(job) = db::fetch_and_lock_next_job(&pool).await? {
            info!(job_id = %job.id, action = ?job.action.to_string(), "claimed job");
            let pool_ref = pool.clone();
            // we'll create a new DockerCli per task
            let docker = DockerCli;
            tokio::spawn(async move {
                if let Err(e) = process_job(pool_ref, docker, job, max_retries_env, backoff_base_seconds).await {
                    error!("error processing job: {}", e);
                }
            });
        } else {
            // nothing to do
            sleep(Duration::from_secs(poll_interval)).await;
        }
    }
}

async fn process_job(pool: PgPool, docker: DockerCli, job: DeploymentJob, default_max_retries: i32, backoff_base_secs: u64) -> Result<()> {
    let job_id = job.id;
    let mut attempts = job.attempts;
    let max_retries = job.max_retries.unwrap_or(default_max_retries);

    loop {
        attempts += 1;
        info!(job_id = %job_id, attempt = attempts, "attempting job");

        // increment DB attempts
        db::increment_attempts(&pool, job_id).await.ok();

        let res = docker.run_action(&job.action, job.image.as_deref(), job.container_name.as_deref(), job.env.as_ref()).await;

        match res {
            Ok(_) => {
                info!(job_id = %job_id, "job succeeded");
                db::mark_job_success(&pool, job_id).await.ok();
                return Ok(());
            }
            Err(e) => {
                let err_str = format!("{}", e);
                error!(job_id = %job_id, attempt = attempts, error = %err_str, "job failed");
                if attempts >= max_retries {
                    db::mark_job_failed(&pool, job_id, &err_str, attempts).await.ok();
                    return Err(e);
                } else {
                    // update last_error and attempts
                    db::mark_job_failed(&pool, job_id, &err_str, attempts).await.ok();
                    // exponential backoff
                    let backoff = backoff_base_secs.saturating_pow(attempts as u32);
                    let wait = Duration::from_secs(backoff);
                    info!(job_id = %job_id, wait = ?wait, "backing off before retry");
                    sleep(wait).await;
                    continue;
                }
            }
        }
    }
}
