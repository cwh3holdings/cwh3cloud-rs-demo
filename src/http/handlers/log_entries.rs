use laravel::prelude::*;

/// Writes one line at each level, so the Logs page has something to show.
pub async fn store() -> Redirect {
    tracing::info!("Demo log line at info level");
    tracing::warn!("Demo log line at warn level");
    tracing::error!("Demo log line at error level");

    Redirect::back().with("status", "Wrote an info, a warn and an error line to the log.")
}
