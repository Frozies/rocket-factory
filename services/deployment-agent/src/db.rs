use crate::model::{DeploymentAction, DeploymentJob, JobState};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

pub async fn connect(database_url: &str) -> Result<PgPool> {
    let pool = PgPool::connect(database_url).await?;
    Ok(pool)
}

pub async fn enqueue_job(
    pool: &PgPool,
    action: &DeploymentAction,
    image: Option<&str>,
    container_name: Option<&str>,
    env: Option<&HashMap<String, String>>,
    scheduled_at: Option<DateTime<Utc>>,
    max_retries: Option<i32>,
) -> Result<Uuid> {
    let env_json = match env {
        Some(map) => serde_json::to_value(map)?,
        None => Value::Null,
    };
    let rec: (Uuid,) = sqlx::query_as(
        r#"INSERT INTO deployments (action, image, container_name, env, state, attempts, max_retries, scheduled_at)
        VALUES ($1, $2, $3, $4, 'pending', 0, $5, $6)
        RETURNING id"#,
    )
    .bind(action.to_string())
    .bind(image)
    .bind(container_name)
    .bind(env_json)
    .bind(max_retries)
    .bind(scheduled_at)
    .fetch_one(pool)
    .await?;

    Ok(rec.0)
}

pub async fn fetch_and_lock_next_job(pool: &PgPool) -> Result<Option<DeploymentJob>> {
    // Atomically claim a pending job and return it using a single SQL statement.
    // This avoids manual transaction handling in Rust and works with multiple agents.
    let rec = sqlx::query(
        r#"WITH cte AS (
            SELECT id FROM deployments
            WHERE state = 'pending' AND (scheduled_at IS NULL OR scheduled_at <= now())
            ORDER BY scheduled_at NULLS FIRST, created_at
            FOR UPDATE SKIP LOCKED
            LIMIT 1
        )
        UPDATE deployments
        SET state = 'running', updated_at = now()
        FROM cte
        WHERE deployments.id = cte.id
        RETURNING deployments.id, action, image, container_name, env, state, attempts, max_retries, last_error, scheduled_at, created_at, updated_at"#,
    )
    .fetch_optional(pool)
    .await?;

    if let Some(row) = rec {
        let id: Uuid = row.get("id");

        let action_str: String = row.get("action");
        let action = match action_str.as_str() {
            "start" => DeploymentAction::Start,
            "stop" => DeploymentAction::Stop,
            "restart" => DeploymentAction::Restart,
            _ => DeploymentAction::Start,
        };

        let env_json: Option<serde_json::Value> = row.get("env");
        let env_map = match env_json {
            Some(serde_json::Value::Object(map)) => {
                let mut hm = HashMap::new();
                for (k, v) in map.into_iter() {
                    if let serde_json::Value::String(s) = v {
                        hm.insert(k, s);
                    } else {
                        hm.insert(k, v.to_string());
                    }
                }
                Some(hm)
            }
            _ => None,
        };

        let job = DeploymentJob {
            id,
            action,
            image: row.get("image"),
            container_name: row.get("container_name"),
            env: env_map,
            state: JobState::Running,
            attempts: row.get::<i32, _>("attempts"),
            max_retries: row.get("max_retries"),
            last_error: row.get("last_error"),
            scheduled_at: row.get("scheduled_at"),
            created_at: row.get::<DateTime<Utc>, _>("created_at"),
            updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
        };

        Ok(Some(job))
    } else {
        Ok(None)
    }
}

pub async fn mark_job_success(pool: &PgPool, job_id: Uuid) -> Result<()> {
    sqlx::query("UPDATE deployments SET state='success', updated_at=now() WHERE id=$1")
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn mark_job_failed(pool: &PgPool, job_id: Uuid, err: &str, attempts: i32) -> Result<()> {
    sqlx::query(
        "UPDATE deployments SET state='failed', last_error=$1, attempts=$2, updated_at=now() WHERE id=$3",
    )
    .bind(err)
    .bind(attempts)
    .bind(job_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn increment_attempts(pool: &PgPool, job_id: Uuid) -> Result<i32> {
    let rec: (i32,) = sqlx::query_as("UPDATE deployments SET attempts = attempts + 1, updated_at=now() WHERE id=$1 RETURNING attempts")
        .bind(job_id)
        .fetch_one(pool)
        .await?;
    Ok(rec.0)
}

pub async fn schedule_retry(pool: &PgPool, job_id: Uuid, attempts: i32, err: &str, delay_seconds: i64) -> Result<()> {
    sqlx::query(
        "UPDATE deployments SET attempts=$1, last_error=$2, scheduled_at=now() + make_interval(secs => $3), state='pending', updated_at=now() WHERE id=$4",
    )
    .bind(attempts)
    .bind(err)
    .bind(delay_seconds)
    .bind(job_id)
    .execute(pool)
    .await?;
    Ok(())
}
