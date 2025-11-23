use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text")] // stored as text in DB
pub enum DeploymentAction {
    Start,
    Stop,
    Restart,
}

impl ToString for DeploymentAction {
    fn to_string(&self) -> String {
        match self {
            DeploymentAction::Start => "start".into(),
            DeploymentAction::Stop => "stop".into(),
            DeploymentAction::Restart => "restart".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobState {
    Pending,
    Running,
    Success,
    Failed,
}

impl ToString for JobState {
    fn to_string(&self) -> String {
        match self {
            JobState::Pending => "pending".into(),
            JobState::Running => "running".into(),
            JobState::Success => "success".into(),
            JobState::Failed => "failed".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentJob {
    pub id: Uuid,
    pub action: DeploymentAction,
    pub image: Option<String>,
    pub container_name: Option<String>,
    pub env: Option<HashMap<String, String>>,
    pub state: JobState,
    pub attempts: i32,
    pub max_retries: Option<i32>,
    pub last_error: Option<String>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

