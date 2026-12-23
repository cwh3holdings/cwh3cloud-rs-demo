use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use serde_json::json;

use crate::http::handlers::{
    bucket_notes, cdn_pictures, demo_emails, demo_jobs, failures, home, live_updates, log_entries, passwords, sessions,
    storage_notes, visits,
};

pub fn routes(route: &mut Router) {
    // The whole demo needs a sign-in. To open it to everyone, remove only this middleware...
    route.middleware(Authenticate).group(demo);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("login"));
    });
    route.post("/logout", sessions::destroy);

    route.get("/set-password", passwords::edit);
    route
        .post("/set-password", passwords::update)
        .middleware(Throttle::per_minute(10).bucket("set-password"));

    route.fallback(async || laravel::abort(404));
}

fn demo(route: &mut Router) {
    route.get("/", home::show);
    route.get("/api/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Every button is limited per account and for everyone together.
    route
        .prefix("/demo")
        .middleware(Throttle::per_minute(10).and(Limit::per_hour(100)))
        .middleware(Throttle::per_minute(30).bucket("demo-buttons").global())
        .group(|route| {
            route.post("/visits", visits::store);
            route.post("/log-entries", log_entries::store);
            route.post("/jobs", demo_jobs::store);
            route.post("/jobs/failing", demo_jobs::store_failing);
            route.post("/storage-notes", storage_notes::store);
            route.post("/bucket-notes", bucket_notes::store);
            route.post("/cdn-pictures", cdn_pictures::store);
            route.post("/emails", demo_emails::store);
            route.post("/live-updates", live_updates::store);
            route.post("/failures", failures::store);
        });
}
