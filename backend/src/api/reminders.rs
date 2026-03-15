use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::Config;
use crate::domain::models::reminder::{CreateReminder, UpdateReminder};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::{tasks, reminders};

/// GET /api/tasks/{task_id}/reminders
pub async fn list(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let list = reminders::list_by_task(&pool, task_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

/// POST /api/tasks/{task_id}/reminders
pub async fn create(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
    body: web::Json<CreateReminder>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let reminder = reminders::create(&pool, Uuid::new_v4(), task_id, body.remind_at, &body.reminder_type).await?;
    Ok(HttpResponse::Created().json(reminder))
}

/// PUT /api/tasks/{task_id}/reminders/{id}
pub async fn update(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<UpdateReminder>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let (task_id, reminder_id) = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let reminder = reminders::update(
        &pool,
        reminder_id,
        task_id,
        body.remind_at,
        body.reminder_type.as_ref(),
    )
    .await?;

    Ok(HttpResponse::Ok().json(reminder))
}

/// DELETE /api/tasks/{task_id}/reminders/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let (task_id, reminder_id) = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let deleted = reminders::delete(&pool, reminder_id, task_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Reminder not found".into()));
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
