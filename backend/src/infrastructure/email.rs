use lettre::{
    message::header::ContentType,
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};

use crate::config::Config;

/// Send an email notification.
pub async fn send_email(
    config: &Config,
    to: &str,
    subject: &str,
    body: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let email = Message::builder()
        .from(config.smtp_from.parse()?)
        .to(to.parse()?)
        .subject(subject)
        .header(ContentType::TEXT_HTML)
        .body(body)?;

    let mailer = if config.smtp_username.is_empty() {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.smtp_host)
            .port(config.smtp_port)
            .build()
    } else {
        let creds = Credentials::new(config.smtp_username.clone(), config.smtp_password.clone());
        AsyncSmtpTransport::<Tokio1Executor>::relay(&config.smtp_host)?
            .credentials(creds)
            .port(config.smtp_port)
            .build()
    };

    mailer.send(email).await?;
    log::info!("Email sent to {to}: {subject}");
    Ok(())
}

/// Build a reminder email body.
pub fn build_reminder_email(task_title: &str, remind_at: &str, locale: &str) -> String {
    let (title, message) = match locale {
        "ru" => ("Напоминание о задаче", format!("Напоминание: задача <strong>{task_title}</strong> запланирована на {remind_at}.")),
        "de" => ("Aufgabenerinnerung", format!("Erinnerung: Aufgabe <strong>{task_title}</strong> ist für {remind_at} geplant.")),
        _ => ("Task Reminder", format!("Reminder: task <strong>{task_title}</strong> is scheduled for {remind_at}.")),
    };

    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"></head>
<body style="font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; max-width: 600px; margin: 0 auto; padding: 20px;">
    <div style="background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); border-radius: 12px; padding: 30px; color: white; text-align: center;">
        <h1 style="margin: 0;">{title}</h1>
    </div>
    <div style="padding: 20px; background: #f8f9fa; border-radius: 0 0 12px 12px;">
        <p style="font-size: 16px; color: #333;">{message}</p>
    </div>
</body>
</html>"#
    )
}
