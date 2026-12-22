use app::jobs::DemoJob;
use app::models::User;
use laravel::db;
use laravel::queue;
use laravel::testing::prelude::*;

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
