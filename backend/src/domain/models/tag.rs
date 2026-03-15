use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tag entity.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Tag {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub color: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// DTO for creating a tag.
#[derive(Debug, Deserialize, validator::Validate)]
pub struct CreateTag {
    #[validate(length(min = 1, message = "Name is required"))]
    pub name: String,
    pub color: Option<String>,
}

/// DTO for updating a tag.
#[derive(Debug, Deserialize)]
pub struct UpdateTag {
    pub name: Option<String>,
    pub color: Option<String>,
}
