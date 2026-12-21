mod inspire;
mod invite_user;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::models::{DemoEvent, DemoEventKind};

/// How long the demo keeps the rows its page counts.
const KEEP_EVENTS_FOR_DAYS: i64 = 7;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(record_heartbeat).every_minute();
    schedule.call(prune_demo_events).daily();
}

/// Records that the scheduler ran, so the demo page can show the last run.
pub async fn record_heartbeat() -> laravel::Result<()> {
    DemoEvent::record(DemoEventKind::Heartbeat).await?;
    tracing::info!("The demo scheduler ran");

    Ok(())
}

/// Deletes the demo's rows that are older than a week, so the table stays small.
pub async fn prune_demo_events() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(KEEP_EVENTS_FOR_DAYS.days());
    let deleted = DemoEvent::query()
        .filter(DemoEvent::created_at.lt(cutoff))
        .delete()
        .await?;
    tracing::info!(deleted, "Pruned old demo rows");

    Ok(())
}
