use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::domain::models::task::{CreateTask, TaskFilters, TaskResponse, UpdateTask};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::{tasks, subtasks, tags, reminders, attachments};
use crate::infrastructure::ws::{WsEvent, WsManager};

/// GET /api/tasks
pub async fn list(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    query: web::Query<TaskFilters>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_list = tasks::list(&pool, user_id, &query).await?;
    Ok(HttpResponse::Ok().json(task_list))
}

/// POST /api/tasks
pub async fn create(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    ws_mgr: web::Data<WsManager>,
    body: web::Json<CreateTask>,
) -> Result<HttpResponse, AppError> {
    body.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;

    let task_id = Uuid::new_v4();
    let task = tasks::create(
        &pool,
        task_id,
        user_id,
        &body.title,
        body.description.as_deref(),
        body.group_id,
        body.priority.unwrap_or(0),
        body.due_date,
    )
    .await?;

    // Set tags if provided
    if let Some(ref tag_ids) = body.tag_ids {
        tasks::set_tags(&pool, task_id, tag_ids).await?;
    }

    // Send WebSocket event
    let task_json = serde_json::to_value(&task).unwrap_or_default();
    ws_mgr.send_to_user(user_id, &WsEvent::TaskCreated(task_json)).await;

    Ok(HttpResponse::Created().json(task))
}

/// GET /api/tasks/{id}
pub async fn get(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    let task = tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    // Load related data
    let task_subtasks = subtasks::list_by_task(&pool, task_id).await?;
    let task_tags = tags::get_for_task(&pool, task_id).await?;
    let task_reminders = reminders::list_by_task(&pool, task_id).await?;
    let task_attachments = attachments::list_by_task(&pool, task_id).await?;

    Ok(HttpResponse::Ok().json(TaskResponse {
        task,
        subtasks: task_subtasks,
        tags: task_tags,
        reminders: task_reminders,
        attachments: task_attachments,
    }))
}

/// PUT /api/tasks/{id}
pub async fn update(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    ws_mgr: web::Data<WsManager>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateTask>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    let task = tasks::update(
        &pool,
        task_id,
        user_id,
        body.title.as_deref(),
        body.description.as_deref(),
        body.group_id,
        body.priority,
        body.is_completed,
        body.due_date,
        body.position,
    )
    .await?;

    // Update tags if provided
    if let Some(ref tag_ids) = body.tag_ids {
        tasks::set_tags(&pool, task_id, tag_ids).await?;
    }

    // Send WebSocket event
    let task_json = serde_json::to_value(&task).unwrap_or_default();
    ws_mgr.send_to_user(user_id, &WsEvent::TaskUpdated(task_json)).await;

    Ok(HttpResponse::Ok().json(task))
}

/// DELETE /api/tasks/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    ws_mgr: web::Data<WsManager>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    let deleted = tasks::delete(&pool, task_id, user_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Task not found".into()));
    }

    ws_mgr.send_to_user(user_id, &WsEvent::TaskDeleted { id: task_id }).await;

    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
