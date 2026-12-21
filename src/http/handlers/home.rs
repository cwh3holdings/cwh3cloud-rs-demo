use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::handlers::{bucket_notes, storage_notes};
use crate::models::{DemoEvent, DemoEventKind, User};

/// What `build.json` in the live Release says about its Build.
#[derive(Default, Deserialize, Serialize)]
struct BuildInfo {
    commit: Option<String>,
    built_at: Option<String>,
}

/// Shows the demo page with what each feature has done so far.
pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let app = &laravel::config().app;

    let signed_in_as = auth.user().await?.map(|user| user.email);
    let build = read_build_info().await;
    let visits = DemoEvent::count_of(DemoEventKind::Visit).await?;
    let last_visit_at = latest_at(DemoEventKind::Visit).await?;
    let heartbeats = DemoEvent::count_of(DemoEventKind::Heartbeat).await?;
    let last_heartbeat_at = latest_at(DemoEventKind::Heartbeat).await?;
    let jobs_succeeded = DemoEvent::count_of(DemoEventKind::JobSucceeded).await?;
    let last_job_at = latest_at(DemoEventKind::JobSucceeded).await?;
    let jobs_waiting: u64 = db::table("jobs").count().await?;
    let jobs_failed: u64 = db::table("failed_jobs").count().await?;
    let storage = storage_notes::summary().await;
    let bucket = bucket_notes::summary().await;

    Ok(inertia::render(
        "Demo",
        props! {
            signed_in_as,
            build,
            environment => app.env.to_string(),
            debug => app.debug,
            app_url => app.url.clone(),
            host => request.host(),
            visits,
            last_visit_at,
            heartbeats,
            last_heartbeat_at,
            jobs_succeeded,
            last_job_at,
            jobs_waiting,
            jobs_failed,
            storage,
            bucket,
        },
    ))
}

async fn latest_at(kind: DemoEventKind) -> laravel::Result<Option<String>> {
    Ok(DemoEvent::latest_of(kind)
        .await?
        .map(|event| event.created_at.to_string()))
}

/// Reads `build.json` from the app's folder. Locally there is none, so the page says so.
async fn read_build_info() -> Option<BuildInfo> {
    let path = laravel::config().app.base_path.join("build.json");
    let contents = tokio::fs::read(path).await.ok()?;

    serde_json::from_slice(&contents).ok()
}
