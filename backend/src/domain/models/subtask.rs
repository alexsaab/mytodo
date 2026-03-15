use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Subtask entity.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Subtask {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub is_completed: bool,
    pub position: i32,
    pub created_at: DateTime<Utc>,
}

/// DTO for creating a subtask.
#[derive(Debug, Deserialize, validator::Validate)]
pub struct CreateSubtask {
    #[validate(length(min = 1, message = "Title is required"))]
    pub title: String,
}

/// DTO for updating a subtask.
#[derive(Debug, Deserialize)]
pub struct UpdateSubtask {
    pub title: Option<String>,
    pub is_completed: Option<bool>,
    pub position: Option<i32>,
}
