use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::{bucket_notes, demo_jobs, failures, home, log_entries, storage_notes, visits};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    // The demo is public, so every button is limited per visitor and for everyone together.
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
            route.post("/failures", failures::store);
        });

    route.fallback(async || laravel::abort(404));
}
