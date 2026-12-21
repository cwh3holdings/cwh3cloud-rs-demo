use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::password_links;
use crate::http::handlers::home;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    /// A `Password`, so it stays out of logs and the session.
    #[validate(required)]
    token: Password,
    #[validate(required, password(min = 12), confirmed)]
    password: Password,
}

/// Shows the form that a link from the `users:invite` command opens.
pub async fn edit() -> Page {
    inertia::render("SetPassword", props! {})
}

/// Saves the new password and signs its owner in.
pub async fn update(auth: Auth<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    let Some(user) = password_links::redeem(&form.email, &form.token, &form.password).await? else {
        invalid!(email => "This link has expired or was already used. Run users:invite again for a new one.");
    };

    auth.login(&user).await?;

    Ok(redirect!(home::show).with("status", "Your password is set and you're signed in."))
}
