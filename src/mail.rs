use laravel::mail::Mailable;
use laravel::prelude::*;

/// The email the demo page sends to the person signed in.
#[derive(Mailable)]
#[mail(subject = "Test email from {app}")]
pub struct DemoEmail {
    pub app: String,
    pub app_url: String,
    pub sent_at: String,
}

impl DemoEmail {
    pub fn new() -> Self {
        let app = &laravel::config().app;

        Self {
            app: app.name.clone(),
            app_url: app.url.to_string(),
            sent_at: laravel::now().format("%Y-%m-%d %H:%M:%S %Z"),
        }
    }
}

impl Default for DemoEmail {
    fn default() -> Self {
        Self::new()
    }
}
