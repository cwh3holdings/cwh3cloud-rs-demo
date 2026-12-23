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
    /// Whether SES refused the last email because the AWS account is still in its sandbox.
    refused_by_sandbox: bool,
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
        if is_sandbox_refusal(&error.to_string(), &user.email) {
            DemoEvent::record(DemoEventKind::EmailRefusedBySandbox).await?;
            return Ok(Redirect::back().with(
                "status",
                "Amazon SES refused the email, because your AWS account is still in its sandbox.",
            ));
        }
        return Ok(Redirect::back().with("status", "Couldn't send the email. The Site's log says why."));
    }
    DemoEvent::record(DemoEventKind::EmailSent).await?;

    let status = format!("Amazon SES accepted an email to {}. Check your inbox.", user.email);
    Ok(Redirect::back().with("status", status))
}

/// Whether SES refused the email because its recipient isn't verified, which it only asks for in the
/// sandbox. The same message can name the sender instead, so look for the recipient. The Site's AWS
/// key may only send, so it can't ask SES about the sandbox directly.
///
/// See <https://docs.aws.amazon.com/ses/latest/dg/troubleshoot-error-messages.html>.
fn is_sandbox_refusal(error: &str, recipient: &str) -> bool {
    error
        .split_once("Email address is not verified.")
        .is_some_and(|(_, failed)| failed.to_lowercase().contains(&recipient.to_lowercase()))
}

pub async fn summary() -> laravel::Result<EmailSummary> {
    let last_sent = DemoEvent::latest_of(DemoEventKind::EmailSent).await?;
    let last_refusal = DemoEvent::latest_of(DemoEventKind::EmailRefusedBySandbox).await?;
    let last_sent_id = last_sent.as_ref().map(|event| event.id);

    Ok(EmailSummary {
        is_set_up: is_set_up(),
        from: laravel::config().mail.from.email().to_owned(),
        sent: DemoEvent::count_of(DemoEventKind::EmailSent).await?,
        last_sent_at: last_sent.map(|event| event.created_at),
        refused_by_sandbox: last_refusal.is_some_and(|refusal| Some(refusal.id) > last_sent_id),
    })
}

#[cfg(test)]
mod tests {
    use super::is_sandbox_refusal;

    #[test]
    fn only_an_unverified_recipient_means_the_sandbox() {
        let refusal = |identity: &str| {
            format!(
                "SES didn't send the email: Email address is not verified. \
                 The following identities failed the check in region US-EAST-1: {identity}"
            )
        };

        assert!(is_sandbox_refusal(&refusal("Carl@example.com"), "carl@example.com"));
        assert!(!is_sandbox_refusal(&refusal("noreply@example.net"), "carl@example.com"));
        assert!(!is_sandbox_refusal("Daily message quota exceeded", "carl@example.com"));
    }
}
