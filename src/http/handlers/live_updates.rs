use laravel::config::broadcasting::ConnectionConfig;
use laravel::prelude::*;
use serde::Serialize;

use crate::events::DemoUpdateSent;

/// What the Realtime Service card needs. The browser connects with the key, which isn't secret.
#[derive(Default, Serialize)]
pub struct RealtimeSummary {
    /// Whether `BROADCAST_CONNECTION` is `reverb`, which turning on Realtime in the Console does.
    is_set_up: bool,
    key: Option<String>,
    endpoint: Option<String>,
}

/// Sends a live update to every open demo page.
pub async fn store() -> laravel::Result<Redirect> {
    if !summary().is_set_up {
        return Ok(Redirect::back().with("status", "Realtime isn't turned on for this Site yet."));
    }

    let update = DemoUpdateSent {
        sent_at: laravel::now().timestamp(),
    };
    if let Err(error) = update.dispatch().await {
        tracing::error!(%error, "couldn't send the demo's live update");
        return Ok(Redirect::back().with("status", "Couldn't send the live update. The Site's log says why."));
    }

    Ok(Redirect::back().with("status", "Sent a live update to every open demo page."))
}

pub fn summary() -> RealtimeSummary {
    let broadcasting = &laravel::config().broadcasting;

    match broadcasting.connections.get(&broadcasting.default) {
        Some(ConnectionConfig::Reverb(reverb)) => RealtimeSummary {
            is_set_up: true,
            key: Some(reverb.key.clone()),
            endpoint: Some(reverb.endpoint.clone()),
        },
        _ => RealtimeSummary::default(),
    }
}
