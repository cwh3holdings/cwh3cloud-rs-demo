use laravel::hash::{self, Password};
use laravel::model::update;
use laravel::prelude::*;
use laravel::{cache, str, url};

use crate::http::handlers::passwords;
use crate::models::User;

/// How long a link works, which its page and the command that prints it both state.
pub const LINK_MINUTES: i64 = 30;

/// Makes a link that lets `user` choose a password once. A new link replaces the last one.
///
/// The token sits after the `#`, which browsers never send, so it can't reach a request log.
pub async fn issue(user: &User) -> laravel::Result<String> {
    let token = str::random(40);
    let hash = hash::make(&token).await?.into_string();
    cache::put(&cache_key(user), hash, LINK_MINUTES.minutes()).await?;

    let link = url::route(
        passwords::edit,
        [("email", user.email.as_str()), ("token", token.as_str())],
    )?;

    Ok(link.replacen('?', "#", 1))
}

/// Saves `password` if `token` is the newest unused link for `email`, and uses the link up.
pub async fn redeem(email: &str, token: &Password, password: &Password) -> laravel::Result<Option<User>> {
    let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(None);
    };
    let key = cache_key(&user);
    let Some(hash) = cache::get::<String>(&key).await? else {
        return Ok(None);
    };

    // Of two requests with the same link, only the one that removes it goes on...
    if !hash::check(token, &hash).await || !cache::forget(&key).await? {
        return Ok(None);
    }

    update!(user { password: password }).await?;

    Ok(Some(user))
}

fn cache_key(user: &User) -> String {
    format!("password-link:{}", user.id)
}
