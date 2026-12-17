use laravel::prelude::*;

use crate::jobs::DemoJob;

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
