use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::http::handlers::{bucket_notes, storage_notes};
use crate::models::{DemoEvent, DemoEventKind, User};

/// What `build.json` in the live Release says about its Build.
#[derive(Default, Deserialize, Serialize)]
struct BuildInfo {
    commit: Option<String>,
    built_at: Option<String>,
}

/// How long after the last recorded run the page says the scheduler stopped. The task runs every
/// minute, so by then two runs in a row are missing, and one late run doesn't raise a false alarm.
const SCHEDULER_STOPPED_AFTER_SECONDS: i64 = 150;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum SchedulerState {
    Running,
    Stopped,
    NeverRun,
}

/// What the Scheduler card shows. The app can't see whether the Scheduler is turned on in the
/// Console, so the state comes only from the runs it recorded.
#[derive(Serialize)]
struct SchedulerSummary {
    state: SchedulerState,
    runs: u64,
    last_run_at: Option<Timestamp>,
    seconds_since_last_run: Option<i64>,
}

/// Shows the demo page with what each feature has done so far.
pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let app = &laravel::config().app;

    let signed_in_as = auth.user().await?.map(|user| user.email);
    let build = read_build_info().await;
    let visits = DemoEvent::count_of(DemoEventKind::Visit).await?;
    let last_visit_at = latest_at(DemoEventKind::Visit).await?;
    let scheduler = scheduler_summary().await?;
    let jobs_succeeded = DemoEvent::count_of(DemoEventKind::JobSucceeded).await?;
    let last_job_at = latest_at(DemoEventKind::JobSucceeded).await?;
    let jobs_waiting: u64 = db::table("jobs").count().await?;
    let jobs_failed: u64 = db::table("failed_jobs").count().await?;
    let storage = storage_notes::summary().await;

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
            scheduler,
            jobs_succeeded,
            last_job_at,
            jobs_waiting,
            jobs_failed,
            storage,
            // Lazy, so the page's scheduler check doesn't read the S3 bucket each time.
            bucket => inertia::lazy(async || bucket_notes::summary().await),
        },
    ))
}

async fn latest_at(kind: DemoEventKind) -> laravel::Result<Option<String>> {
    Ok(DemoEvent::latest_of(kind)
        .await?
        .map(|event| event.created_at.to_string()))
}

async fn scheduler_summary() -> laravel::Result<SchedulerSummary> {
    let runs = DemoEvent::count_of(DemoEventKind::Heartbeat).await?;
    let last_run_at = DemoEvent::latest_of(DemoEventKind::Heartbeat)
        .await?
        .map(|event| event.created_at);
    let seconds_since_last_run = last_run_at.map(|at| at.diff_in_seconds(&laravel::now().timestamp()));
    let state = match seconds_since_last_run {
        None => SchedulerState::NeverRun,
        Some(seconds) if seconds > SCHEDULER_STOPPED_AFTER_SECONDS => SchedulerState::Stopped,
        Some(_) => SchedulerState::Running,
    };

    Ok(SchedulerSummary {
        state,
        runs,
        last_run_at,
        seconds_since_last_run,
    })
}

/// Reads `build.json` from the app's folder. Locally there is none, so the page says so.
async fn read_build_info() -> Option<BuildInfo> {
    let path = laravel::config().app.base_path.join("build.json");
    let contents = tokio::fs::read(path).await.ok()?;

    serde_json::from_slice(&contents).ok()
}
