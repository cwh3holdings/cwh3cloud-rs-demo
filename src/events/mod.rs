use laravel::event::Event;
use laravel::time::Timestamp;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// A live update that every open demo page shows without a reload.
///
/// It goes out right away instead of through the queue, so the card works with the Queue off and
/// the page can say whether Reverb took it.
#[derive(Event)]
#[event(broadcast(private = "demo-updates", immediately))]
pub struct DemoUpdateSent {
    pub sent_at: Timestamp,
}
