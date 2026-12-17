use laravel::prelude::*;

/// Fails on purpose with a 500, so the error shows in the Site's logs and requests.
pub async fn store() -> laravel::Result<Redirect> {
    tracing::error!("The demo's error button was pressed");

    Err(laravel::Error::msg("The demo failed this request on purpose."))
}
