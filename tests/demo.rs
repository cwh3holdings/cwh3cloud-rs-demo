use app::events::DemoUpdateSent;
use app::jobs::DemoJob;
use app::mail::DemoEmail;
use app::models::{DemoEvent, DemoEventKind, User};
use laravel::broadcast;
use laravel::db;
use laravel::mail;
use laravel::queue;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn adding_a_row_saves_it_and_shows_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/demo/visits")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    app.assert_database_count("demo_events", 1).await;
    app.get("/").acting_as(&user).await.assert_inertia().equals("visits", 1);

    Ok(())
}

#[laravel::test]
async fn the_queue_buttons_queue_a_job(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post("/demo/jobs")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();
    app.post("/demo/jobs/failing")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    queue.assert_pushed_times::<DemoJob>(2);
    queue.assert_pushed_where::<DemoJob>(|job| !job.should_fail);
    queue.assert_pushed_where::<DemoJob>(|job| job.should_fail);

    Ok(())
}

#[laravel::test]
async fn the_demo_job_records_a_row_when_it_succeeds(app: Application) {
    app.job(DemoJob { should_fail: false }).await.assert_succeeded();

    app.assert_database_count("demo_events", 1).await;
}

#[laravel::test]
async fn the_failing_demo_job_fails(app: Application) {
    app.job(DemoJob { should_fail: true }).await.assert_failed();

    app.assert_database_count("demo_events", 0).await;
}

/// Adds a job to the table the way the queue does, held by a worker if `reserved_at` is set.
async fn add_job(available_at: Timestamp, reserved_at: Option<Timestamp>) -> laravel::Result<()> {
    db::table("jobs")
        .insert(db::values! {
            queue: "default",
            payload: "{}",
            attempts: 0,
            reserved_at: reserved_at,
            available_at: available_at,
            created_at: available_at,
        })
        .await?;

    Ok(())
}

async fn assert_queue_state(app: &Application, user: &User, state: &str) {
    app.get("/")
        .acting_as(user)
        .await
        .assert_inertia()
        .equals("queue.state", state);
}

#[laravel::test]
async fn the_page_says_the_queue_stopped_when_a_due_job_is_left_waiting(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.freeze_second();
    assert_queue_state(&app, &user, "idle").await;

    add_job(laravel::now().timestamp(), None).await?;
    app.travel(60.seconds());
    assert_queue_state(&app, &user, "waiting").await;

    app.travel(60.seconds());
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("queue.state", "stopped")
        .equals("queue.waiting", 1)
        .equals("queue.seconds_waiting", 120);

    Ok(())
}

#[laravel::test]
async fn a_busy_or_delayed_queue_isnt_reported_as_stopped(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.freeze_second();
    let now = laravel::now().timestamp();

    add_job(now.plus(1.hour()), None).await?;
    assert_queue_state(&app, &user, "idle").await;

    // A long backlog, while a worker holds one job.
    add_job(now.minus(10.minutes()), None).await?;
    add_job(now.minus(10.minutes()), Some(now)).await?;
    assert_queue_state(&app, &user, "running").await;

    // The worker went away without finishing its job.
    app.travel(3.minutes());
    assert_queue_state(&app, &user, "stopped").await;

    Ok(())
}

#[laravel::test]
async fn the_page_says_the_queue_is_running_after_a_job_ends(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.job(DemoJob { should_fail: false }).await.assert_succeeded();
    assert_queue_state(&app, &user, "running").await;

    app.travel(5.minutes());
    assert_queue_state(&app, &user, "idle").await;

    Ok(())
}

#[laravel::test]
async fn the_error_button_answers_with_a_server_error(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/demo/failures").acting_as(&user).await.assert_server_error();

    Ok(())
}

#[laravel::test]
async fn the_log_button_comes_back_to_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/demo/log-entries")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    Ok(())
}

#[laravel::test]
async fn the_page_says_the_scheduler_is_running_after_a_recent_run(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app::console::record_heartbeat().await?;

    // One late or missed run isn't reported as stopped.
    app.travel(110.seconds());

    app.assert_database_count("demo_events", 1).await;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("scheduler.state", "running")
        .equals("scheduler.runs", 1);

    Ok(())
}

#[laravel::test]
async fn the_page_says_the_scheduler_stopped_when_runs_are_missing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.freeze_second();
    let last_run_at = laravel::now().timestamp();
    app::console::record_heartbeat().await?;

    app.travel(3.minutes());

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("scheduler.state", "stopped")
        .equals("scheduler.last_run_at", last_run_at.to_string())
        .equals("scheduler.seconds_since_last_run", 180);

    app::console::record_heartbeat().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("scheduler.state", "running");

    Ok(())
}

#[laravel::test]
async fn the_page_says_the_scheduler_never_ran(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("scheduler.state", "never_run")
        .equals("scheduler.runs", 0)
        .equals("scheduler.last_run_at", ());

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_only_rows_older_than_a_week(app: Application) -> laravel::Result<()> {
    let old = laravel::now().minus(8.days());
    db::table("demo_events")
        .insert(db::values! { kind: "visit", created_at: old.clone(), updated_at: old })
        .await?;
    app::console::record_heartbeat().await?;

    app::console::prune_demo_events().await?;

    app.assert_database_count("demo_events", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_storage_button_writes_a_readable_time(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/demo/storage-notes")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    let summary = app::http::handlers::storage_notes::summary().await;
    let line = summary.last_line.expect("the button writes a line");
    let time = line
        .strip_prefix("Written at ")
        .expect("the line starts with Written at");
    assert_eq!(
        time.len(),
        "2026-12-17 23:04:25 UTC".len(),
        "unexpected time format: {time}"
    );
    assert!(time.ends_with(" UTC"), "unexpected time format: {time}");

    Ok(())
}

fn app_with_storage() -> Application {
    app::testing::configure()
        .with_envs([("FILESYSTEM_DISK", "s3"), ("AWS_BUCKET", "demo-bucket")])
        .create()
}

#[laravel::test]
async fn the_bucket_card_says_storage_is_not_set_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("bucket.is_set_up", false);
    app.post("/demo/bucket-notes")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    Ok(())
}

#[laravel::test(app = app_with_storage)]
async fn the_bucket_button_writes_to_the_s3_disk(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let disk = laravel::storage::fake("s3")?;

    app.post("/demo/bucket-notes")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    disk.assert_exists("demo/notes.txt").await;
    let summary = app::http::handlers::bucket_notes::summary().await;
    assert!(summary.is_set_up);
    assert_eq!(summary.bucket.as_deref(), Some("demo-bucket"));
    assert_eq!(summary.lines, 1);
    assert!(summary.problem.is_none());

    Ok(())
}

#[laravel::test(app = app_with_storage)]
async fn the_cdn_card_says_the_cdn_is_not_set_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let disk = laravel::storage::fake("s3")?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cdn.is_set_up", false);
    app.post("/demo/cdn-pictures")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    assert!(pictures(&disk).await?.is_empty());

    Ok(())
}

fn app_with_cdn() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILESYSTEM_DISK", "s3"),
            ("AWS_BUCKET", "demo-bucket"),
            ("AWS_URL", "https://cdn.example.com"),
        ])
        .create()
}

async fn pictures(disk: &laravel::storage::Disk) -> laravel::Result<Vec<String>> {
    disk.files("public/demo").try_collect().await
}

#[laravel::test(app = app_with_cdn)]
async fn the_cdn_button_replaces_the_picture_with_one_under_a_new_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let disk = laravel::storage::fake("s3")?;
    app.freeze_second();

    let mut published = Vec::new();
    for _ in 0..2 {
        app.post("/demo/cdn-pictures")
            .acting_as(&user)
            .from("/")
            .await
            .assert_redirect_back();
        let pictures = pictures(&disk).await?;
        assert_eq!(pictures.len(), 1, "only the newest picture is kept: {pictures:?}");
        published.extend(pictures);
        app.travel(5.seconds());
    }
    assert_ne!(published[0], published[1]);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cdn.is_set_up", true)
        .equals("cdn.base_url", "https://cdn.example.com");

    Ok(())
}

#[laravel::test]
async fn the_email_button_sends_nothing_until_email_is_set_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("email.is_set_up", false);
    app.post("/demo/emails")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    mail.assert_nothing_sent();
    app.assert_database_count("demo_events", 0).await;

    Ok(())
}

fn app_with_email() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "ses"), ("MAIL_FROM_ADDRESS", "noreply@example.com")])
        .create()
}

#[laravel::test(app = app_with_email)]
async fn the_email_button_emails_only_the_signed_in_person(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/demo/emails")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    mail.assert_sent_times::<DemoEmail>(1);
    mail.assert_sent_where::<DemoEmail>(|sent| {
        sent.has_to(&user.email) && sent.html().is_some_and(|html| html.contains("The Email Service works"))
    });
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("email.is_set_up", true)
        .equals("email.from", "noreply@example.com")
        .equals("email.sent", 1);

    Ok(())
}

#[laravel::test(app = app_with_email)]
async fn the_page_says_ses_is_in_its_sandbox_until_an_email_gets_through(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (event, refused) in [
        (DemoEventKind::EmailRefusedBySandbox, true),
        (DemoEventKind::EmailSent, false),
        (DemoEventKind::EmailRefusedBySandbox, true),
    ] {
        DemoEvent::record(event).await?;
        app.get("/")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("email.refused_by_sandbox", refused);
    }

    Ok(())
}

#[laravel::test]
async fn the_realtime_button_sends_nothing_until_realtime_is_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("realtime.is_set_up", false);
    app.post("/demo/live-updates")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    broadcasts.assert_nothing_broadcasted();

    Ok(())
}

fn app_with_realtime() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "123456"),
            ("REVERB_APP_KEY", "demo-reverb-key"),
            ("REVERB_APP_SECRET", "demo-reverb-secret"),
            // Nothing listens on this port.
            ("REVERB_HOST", "127.0.0.1"),
            ("REVERB_PORT", "9"),
            ("REVERB_SCHEME", "http"),
        ])
        .create()
}

#[laravel::test(app = app_with_realtime)]
async fn the_realtime_button_sends_an_update_on_the_private_channel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.post("/demo/live-updates")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back();

    broadcasts.assert_broadcasted_where::<DemoUpdateSent>(|event| {
        event.channels == ["private-demo-updates"] && event.payload["sent_at"].is_string()
    });

    Ok(())
}

#[laravel::test(app = app_with_realtime)]
async fn the_page_gives_the_browser_the_reverb_key_but_never_the_secret(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_dont_see("demo-reverb-secret")
        .assert_inertia()
        .equals("realtime.is_set_up", true)
        .equals("realtime.key", "demo-reverb-key")
        .equals("realtime.endpoint", "http://127.0.0.1:9");

    Ok(())
}

#[laravel::test(app = app_with_realtime)]
async fn an_update_reverb_doesnt_take_is_explained(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/demo/live-updates")
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Couldn't send the live update. The Site's log says why.");

    Ok(())
}

#[laravel::test(app = app_with_realtime)]
async fn only_signed_in_people_can_listen_to_live_updates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let listen = [("channel_name", "private-demo-updates"), ("socket_id", "123.456")];

    app.post("/broadcasting/auth").form(listen).await.assert_forbidden();
    app.post("/broadcasting/auth")
        .form(listen)
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn pressing_a_button_too_often_says_so_without_leaving_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..10 {
        app.post("/demo/visits")
            .acting_as(&user)
            .from("/")
            .await
            .assert_redirect_back();
    }

    app.post("/demo/visits")
        .acting_as(&user)
        .from("/")
        .header("X-Inertia", "true")
        .await
        .assert_redirect_back()
        .assert_session_has(
            "status",
            "That was a lot of button presses. Wait a minute, then try again.",
        );
    app.post("/demo/visits").acting_as(&user).await.assert_status(429);
    app.assert_database_count("demo_events", 10).await;

    Ok(())
}
