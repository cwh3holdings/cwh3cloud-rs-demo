use laravel::auth::Authenticated;
use laravel::mail;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::mail::DemoEmail;
use crate::models::{DemoEvent, DemoEventKind, User};

/// What the Email Service card shows.
#[derive(Serialize)]
pub struct EmailSummary {
    /// Whether `MAIL_MAILER` is `ses`, which setting up Email in the Console does.
    is_set_up: bool,
    from: String,
    sent: u64,
    last_sent_at: Option<Timestamp>,
}

fn is_set_up() -> bool {
    laravel::config().mail.default == "ses"
}

/// Emails the signed-in person, and nobody else, so the demo can't be used to email strangers.
pub async fn store(user: Authenticated<User>) -> laravel::Result<Redirect> {
    if !is_set_up() {
        return Ok(Redirect::back().with("status", "Email isn't set up for this Site yet."));
    }

    // Sent right away instead of from the queue, so the page can say whether SES took it.
    if let Err(error) = mail::to(&user.email).send(DemoEmail::new()).await {
        tracing::error!(%error, "couldn't send the demo's email");
        return Ok(Redirect::back().with("status", "Couldn't send the email. The Site's log says why."));
    }
    DemoEvent::record(DemoEventKind::EmailSent).await?;

    let status = format!("Amazon SES accepted an email to {}. Check your inbox.", user.email);
    Ok(Redirect::back().with("status", status))
}

pub async fn summary() -> laravel::Result<EmailSummary> {
    Ok(EmailSummary {
        is_set_up: is_set_up(),
        from: laravel::config().mail.from.email().to_owned(),
        sent: DemoEvent::count_of(DemoEventKind::EmailSent).await?,
        last_sent_at: DemoEvent::latest_of(DemoEventKind::EmailSent)
            .await?
            .map(|event| event.created_at),
    })
}
