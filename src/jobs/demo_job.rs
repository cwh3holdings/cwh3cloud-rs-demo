use laravel::queue::{Attempt, Queueable, job};

use crate::models::{DemoEvent, DemoEventKind};

/// A job the demo page queues to show the queue at work: it either finishes after a short wait
/// or fails on purpose, so it lands in the failed jobs.
#[derive(Queueable)]
pub struct DemoJob {
    pub should_fail: bool,
}

#[job(name = "demo.job", tries = 1, timeout = 30.seconds())]
impl DemoJob {
    async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        if self.should_fail {
            tracing::warn!(id = %attempt.id(), "The demo job is failing on purpose");
            return Err(laravel::Error::msg("This demo job fails on purpose."));
        }

        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        DemoEvent::record(DemoEventKind::JobSucceeded).await?;
        tracing::info!(id = %attempt.id(), "The demo job finished");

        Ok(())
    }
}
