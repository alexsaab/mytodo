use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::domain::models::subtask::{CreateSubtask, UpdateSubtask};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::{tasks, subtasks};

/// GET /api/tasks/{task_id}/subtasks
pub async fn list(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    // Verify task ownership
    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let list = subtasks::list_by_task(&pool, task_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

/// POST /api/tasks/{task_id}/subtasks
pub async fn create(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
    body: web::Json<CreateSubtask>,
) -> Result<HttpResponse, AppError> {
    body.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let subtask = subtasks::create(&pool, Uuid::new_v4(), task_id, &body.title).await?;
    Ok(HttpResponse::Created().json(subtask))
}

/// PUT /api/tasks/{task_id}/subtasks/{id}
pub async fn update(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<UpdateSubtask>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let (task_id, subtask_id) = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let subtask = subtasks::update(
        &pool,
        subtask_id,
        task_id,
        body.title.as_deref(),
        body.is_completed,
        body.position,
    )
    .await?;

    Ok(HttpResponse::Ok().json(subtask))
}

/// DELETE /api/tasks/{task_id}/subtasks/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let (task_id, subtask_id) = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let deleted = subtasks::delete(&pool, subtask_id, task_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Subtask not found".into()));
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
