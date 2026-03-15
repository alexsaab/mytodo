mod api;
mod config;
mod domain;
mod errors;
mod infrastructure;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer, middleware::Logger};
use sqlx::postgres::PgPoolOptions;

use crate::config::Config;
use crate::infrastructure::ws::WsManager;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load .env file
    dotenvy::dotenv().ok();
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    // Load configuration
    let config = Config::from_env().expect("Failed to load configuration");
    log::info!("Starting TaskControl backend on {}:{}", config.host, config.port);

    // Database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    log::info!("Database migrations applied successfully");

    // Create upload directory
    std::fs::create_dir_all(&config.upload_dir).expect("Failed to create upload directory");

    // WebSocket manager
    let ws_manager = WsManager::new();

    // Start reminder background task
    let reminder_pool = pool.clone();
    let reminder_config = config.clone();
    let reminder_ws = ws_manager.clone();
    tokio::spawn(async move {
        reminder_worker(reminder_pool, reminder_config, reminder_ws).await;
    });

    let bind_addr = format!("{}:{}", config.host, config.port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&config.frontend_url)
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::CONTENT_TYPE,
                actix_web::http::header::ACCEPT,
            ])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(config.clone()))
            .app_data(web::Data::new(ws_manager.clone()))
            .app_data(web::PayloadConfig::new(10 * 1024 * 1024)) // 10MB
            .configure(api::configure)
    })
    .bind(&bind_addr)?
    .run()
    .await
}

/// Background worker that checks for pending reminders and sends notifications.
async fn reminder_worker(pool: sqlx::PgPool, config: Config, ws_manager: WsManager) {
    use crate::infrastructure::db::reminders;
    use crate::infrastructure::email;
    use crate::infrastructure::ws::WsEvent;

    log::info!("Reminder worker started");

    loop {
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;

        match reminders::get_pending(&pool).await {
            Ok(pending) => {
                for pr in pending {
                    log::info!("Processing reminder {} for task '{}'", pr.id, pr.title);

                    // Send WebSocket notification
                    let reminder_json = serde_json::json!({
                        "id": pr.id,
                        "task_id": pr.task_id,
                        "title": pr.title,
                        "remind_at": pr.remind_at,
                        "reminder_type": pr.reminder_type,
                    });

                    ws_manager
                        .send_to_user(pr.user_id, &WsEvent::Reminder(reminder_json))
                        .await;

                    // Send email if type is email
                    if pr.reminder_type == crate::domain::models::reminder::ReminderType::Email {
                        let body = email::build_reminder_email(
                            &pr.title,
                            &pr.remind_at.format("%Y-%m-%d %H:%M").to_string(),
                            "en",
                        );
                        if let Err(e) = email::send_email(&config, &pr.email, "TaskControl Reminder", body).await {
                            log::error!("Failed to send reminder email: {e}");
                        }
                    }

                    // Mark as sent
                    if let Err(e) = reminders::mark_sent(&pool, pr.id).await {
                        log::error!("Failed to mark reminder as sent: {e}");
                    }
                }
            }
            Err(e) => {
                log::error!("Failed to fetch pending reminders: {e}");
            }
        }
    }
}
