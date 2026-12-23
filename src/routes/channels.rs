use laravel::auth::Authenticated;
use laravel::broadcast::Channels;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("demo-updates", demo_updates);
}

/// Anyone signed in may listen. Asking for the user is what refuses guests.
async fn demo_updates(_user: Authenticated<User>) -> bool {
    true
}
