use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Something the demo did that its page shows, such as a button press or a scheduler run.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DemoEventKind {
    /// Someone pressed "Add a row" on the demo page.
    Visit,
    /// The scheduler ran the every-minute task.
    Heartbeat,
    /// A queued job ran to the end.
    JobSucceeded,
    /// Amazon SES accepted an email from the demo page.
    EmailSent,
    /// Amazon SES refused an email because the AWS account is still in its sandbox.
    EmailRefusedBySandbox,
}

#[model]
pub struct DemoEvent {
    pub id: u64,
    pub kind: DemoEventKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl DemoEvent {
    pub async fn record(kind: DemoEventKind) -> laravel::Result<DemoEvent> {
        create!(DemoEvent { kind }).await
    }

    pub async fn count_of(kind: DemoEventKind) -> laravel::Result<u64> {
        DemoEvent::query().filter(DemoEvent::kind.eq(kind)).count().await
    }

    pub async fn latest_of(kind: DemoEventKind) -> laravel::Result<Option<DemoEvent>> {
        DemoEvent::query()
            .filter(DemoEvent::kind.eq(kind))
            .latest(DemoEvent::id)
            .first()
            .await
    }
}
