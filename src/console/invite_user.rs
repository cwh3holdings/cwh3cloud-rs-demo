use laravel::console::{Console, command};
use laravel::model::create;
use laravel::str;
use laravel::validation::Validate;

use crate::actions::password_links::{self, LINK_MINUTES};
use crate::models::User;

#[derive(Validate)]
struct Invitation {
    #[validate(required, email, max_length(255))]
    email: String,
}

/// Print a one-time link to choose a password, creating the account if it's new.
#[command("users:invite")]
async fn invite_user(
    /// The email address the person signs in with.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let invitation = Invitation {
        email: email.trim().to_lowercase(),
    };
    if invitation.validate().await.is_err() {
        console.error("That isn't an email address.");
        return Ok(1);
    }

    // Nobody learns this password, so the account can't be used until its link is...
    let user = User::first_or_create(
        User::email.eq(&invitation.email),
        create!(User {
            name: &invitation.email,
            password: str::random(60),
            ..
        }),
    )
    .await?;

    let link = password_links::issue(&user).await?;
    console.line(format!(
        "Open this link to choose a password for {}. It works once, for {LINK_MINUTES} minutes:",
        user.email
    ));
    console.line(link);

    Ok(0)
}
