pub mod auth;
pub mod tasks;
pub mod subtasks;
pub mod groups;
pub mod tags;
pub mod reminders;
pub mod files;
pub mod ws;

use actix_web::web;

/// Configure all API routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            // Auth
            .route("/auth/register", web::post().to(auth::register))
            .route("/auth/login", web::post().to(auth::login))
            .route("/auth/refresh", web::post().to(auth::refresh_token))
            .route("/auth/logout", web::post().to(auth::logout))
            .route("/auth/profile", web::get().to(auth::get_profile))
            .route("/auth/profile", web::put().to(auth::update_profile))
            // Tasks
            .route("/tasks", web::get().to(tasks::list))
            .route("/tasks", web::post().to(tasks::create))
            .route("/tasks/{id}", web::get().to(tasks::get))
            .route("/tasks/{id}", web::put().to(tasks::update))
            .route("/tasks/{id}", web::delete().to(tasks::delete))
            // Subtasks
            .route("/tasks/{task_id}/subtasks", web::get().to(subtasks::list))
            .route("/tasks/{task_id}/subtasks", web::post().to(subtasks::create))
            .route("/tasks/{task_id}/subtasks/{id}", web::put().to(subtasks::update))
            .route("/tasks/{task_id}/subtasks/{id}", web::delete().to(subtasks::delete))
            // Groups
            .route("/groups", web::get().to(groups::list))
            .route("/groups", web::post().to(groups::create))
            .route("/groups/{id}", web::get().to(groups::get))
            .route("/groups/{id}", web::put().to(groups::update))
            .route("/groups/{id}", web::delete().to(groups::delete))
            // Tags
            .route("/tags", web::get().to(tags::list))
            .route("/tags", web::post().to(tags::create))
            .route("/tags/{id}", web::put().to(tags::update))
            .route("/tags/{id}", web::delete().to(tags::delete))
            // Reminders
            .route("/tasks/{task_id}/reminders", web::get().to(reminders::list))
            .route("/tasks/{task_id}/reminders", web::post().to(reminders::create))
            .route("/tasks/{task_id}/reminders/{id}", web::put().to(reminders::update))
            .route("/tasks/{task_id}/reminders/{id}", web::delete().to(reminders::delete))
            // Files
            .route("/tasks/{task_id}/files", web::get().to(files::list))
            .route("/tasks/{task_id}/files", web::post().to(files::upload))
            .route("/files/{id}", web::get().to(files::download))
            .route("/tasks/{task_id}/files/{id}", web::delete().to(files::delete))
            // WebSocket
            .route("/ws", web::get().to(ws::ws_handler)),
    );
}
