use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use sqlx::PgPool;
use std::io::Write;
use uuid::Uuid;

use crate::config::Config;
use crate::domain::models::attachment;
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::{tasks, attachments};

/// GET /api/tasks/{task_id}/files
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

    let list = attachments::list_by_task(&pool, task_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

/// POST /api/tasks/{task_id}/files — multipart file upload
pub async fn upload(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
    mut payload: Multipart,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let task_id = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let max_size = config.max_file_size_mb * 1024 * 1024;
    let mut uploaded = vec![];

    while let Some(item) = payload.next().await {
        let mut field = item.map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?;

        let original_name = field.content_disposition()
            .and_then(|cd| cd.get_filename().map(|s| s.to_string()))
            .unwrap_or_else(|| "unknown".to_string());

        // Check extension
        let ext = original_name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_lowercase();

        if !attachment::is_extension_allowed(&ext) {
            return Err(AppError::BadRequest(format!(
                "File type .{ext} is not allowed. Allowed: {:?}",
                attachment::ALLOWED_EXTENSIONS
            )));
        }

        // Generate unique filename
        let file_id = Uuid::new_v4();
        let filename = format!("{file_id}.{ext}");
        let filepath = format!("{}/{filename}", config.upload_dir);

        // Ensure upload dir exists
        std::fs::create_dir_all(&config.upload_dir)
            .map_err(|e| AppError::Internal(format!("Failed to create upload dir: {e}")))?;

        // Write file
        let mut file = std::fs::File::create(&filepath)
            .map_err(|e| AppError::Internal(format!("Failed to create file: {e}")))?;

        let mut total_size: usize = 0;
        while let Some(chunk) = field.next().await {
            let data = chunk.map_err(|e| AppError::BadRequest(format!("Read error: {e}")))?;
            total_size += data.len();

            if total_size > max_size {
                // Clean up the file
                let _ = std::fs::remove_file(&filepath);
                return Err(AppError::PayloadTooLarge(format!(
                    "File exceeds maximum size of {}MB",
                    config.max_file_size_mb
                )));
            }

            file.write_all(&data)
                .map_err(|e| AppError::Internal(format!("Write error: {e}")))?;
        }

        let content_type = mime_guess::from_ext(&ext).first_or_octet_stream().to_string();

        let att = attachments::create(
            &pool,
            file_id,
            task_id,
            &filename,
            &original_name,
            &content_type,
            total_size as i64,
        )
        .await?;

        uploaded.push(att);
    }

    Ok(HttpResponse::Created().json(uploaded))
}

/// GET /api/files/{id} — download a file
pub async fn download(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let _user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let file_id = path.into_inner();

    let att = attachments::find_by_id(&pool, file_id)
        .await?
        .ok_or_else(|| AppError::NotFound("File not found".into()))?;

    let filepath = format!("{}/{}", config.upload_dir, att.filename);
    let data = std::fs::read(&filepath)
        .map_err(|e| AppError::Internal(format!("Failed to read file: {e}")))?;

    Ok(HttpResponse::Ok()
        .content_type(att.content_type)
        .insert_header(("Content-Disposition", format!("attachment; filename=\"{}\"", att.original_name)))
        .body(data))
}

/// DELETE /api/tasks/{task_id}/files/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let (task_id, file_id) = path.into_inner();

    tasks::find_by_id(&pool, task_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let att = attachments::delete(&pool, file_id, task_id)
        .await?
        .ok_or_else(|| AppError::NotFound("File not found".into()))?;

    // Delete physical file
    let filepath = format!("{}/{}", config.upload_dir, att.filename);
    let _ = std::fs::remove_file(&filepath);

    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
