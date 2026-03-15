use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Task entity.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Task {
    pub id: Uuid,
    pub user_id: Uuid,
    pub group_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub priority: i16,
    pub is_completed: bool,
    pub due_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// DTO for creating a task.
#[derive(Debug, Deserialize, validator::Validate)]
pub struct CreateTask {
    #[validate(length(min = 1, message = "Title is required"))]
    pub title: String,
    pub description: Option<String>,
    pub group_id: Option<Uuid>,
    pub priority: Option<i16>,
    pub due_date: Option<NaiveDate>,
    pub tag_ids: Option<Vec<Uuid>>,
}

/// DTO for updating a task.
#[derive(Debug, Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub description: Option<String>,
    pub group_id: Option<Uuid>,
    pub priority: Option<i16>,
    pub is_completed: Option<bool>,
    pub due_date: Option<NaiveDate>,
    pub position: Option<i32>,
    pub tag_ids: Option<Vec<Uuid>>,
}

/// Full task response with related data.
#[derive(Debug, Serialize)]
pub struct TaskResponse {
    #[serde(flatten)]
    pub task: Task,
    pub subtasks: Vec<super::subtask::Subtask>,
    pub tags: Vec<super::tag::Tag>,
    pub reminders: Vec<super::reminder::Reminder>,
    pub attachments: Vec<super::attachment::Attachment>,
}

/// Query filters for listing tasks.
#[derive(Debug, Deserialize)]
pub struct TaskFilters {
    pub group_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub is_completed: Option<bool>,
    pub priority: Option<i16>,
    pub due_before: Option<NaiveDate>,
    pub due_after: Option<NaiveDate>,
    pub search: Option<String>,
}
