use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::jobs::DemoJob;
use crate::models::{DemoEvent, DemoEventKind};

/// How long jobs may wait with nothing picked up before the page says the queue stopped. It is
/// longer than the minute a worker's hold on a job lasts, so a restart doesn't raise a false alarm.
const STOPPED_AFTER_SECONDS: i64 = 90;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum QueueState {
    /// A worker held or ended a job a moment ago.
    Running,
    /// A job is due, and it's too soon to say that nothing will pick it up.
    Waiting,
    /// A job is due and nothing has picked one up for a while.
    Stopped,
    /// Nothing is due, so there is no sign of whether a worker would run.
    Idle,
}

/// What the Queue card shows. The app can't see whether the Queue is turned on in the Console, so
/// the state comes only from what happens to its jobs.
#[derive(Serialize)]
pub struct QueueSummary {
    state: QueueState,
    waiting: u64,
    failed: u64,
    finished: u64,
    last_finished_at: Option<Timestamp>,
    /// How long the job that is due first has waited.
    seconds_waiting: Option<i64>,
}

/// Queues a job that waits two seconds, then adds a row.
pub async fn store() -> laravel::Result<Redirect> {
    DemoJob { should_fail: false }.dispatch().await?;

    Ok(Redirect::back().with("status", "Queued a job that should succeed."))
}

/// Queues a job that fails on purpose, so it shows up as a failed job.
pub async fn store_failing() -> laravel::Result<Redirect> {
    DemoJob { should_fail: true }.dispatch().await?;

    Ok(Redirect::back().with("status", "Queued a job that will fail on purpose."))
}

/// Works out for the demo page whether anything is picking up the queue's jobs.
pub async fn summary() -> laravel::Result<QueueSummary> {
    let now = laravel::now().timestamp();
    let last_finished_at = DemoEvent::latest_of(DemoEventKind::JobSucceeded)
        .await?
        .map(|event| event.created_at);
    let last_failed_at: Option<Timestamp> = db::table("failed_jobs").max("failed_at").await?;
    let last_held_at: Option<Timestamp> = db::table("jobs").max("reserved_at").await?;
    let last_worked_at = [last_finished_at, last_failed_at, last_held_at]
        .into_iter()
        .flatten()
        .max();
    // A worker keeps renewing `reserved_at` while it runs a job, so an old one was abandoned.
    let due_since: Option<Timestamp> = db::table("jobs")
        .filter(db::raw!("coalesce(reserved_at, available_at) <= {now}"))
        .min(db::raw!("coalesce(reserved_at, available_at)"))
        .await?;

    let is_recent = |at: Timestamp| at.diff_in_seconds(&now) <= STOPPED_AFTER_SECONDS;
    let state = match due_since {
        _ if last_worked_at.is_some_and(is_recent) => QueueState::Running,
        Some(since) if is_recent(since) => QueueState::Waiting,
        Some(_) => QueueState::Stopped,
        None => QueueState::Idle,
    };

    Ok(QueueSummary {
        state,
        waiting: db::table("jobs").count().await?,
        failed: db::table("failed_jobs").count().await?,
        finished: DemoEvent::count_of(DemoEventKind::JobSucceeded).await?,
        last_finished_at,
        seconds_waiting: due_since.map(|since| since.diff_in_seconds(&now)),
    })
}
