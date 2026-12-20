use app::jobs::DemoJob;
use laravel::db;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn adding_a_row_saves_it_and_shows_it(app: Application) {
    app.post("/demo/visits").from("/").await.assert_redirect_back();

    app.assert_database_count("demo_events", 1).await;
    app.get("/").await.assert_inertia().equals("visits", 1);
}

#[laravel::test]
async fn the_queue_buttons_queue_a_job(app: Application) {
    let queue = queue::fake();

    app.post("/demo/jobs").from("/").await.assert_redirect_back();
    app.post("/demo/jobs/failing").from("/").await.assert_redirect_back();

    queue.assert_pushed_times::<DemoJob>(2);
    queue.assert_pushed_where::<DemoJob>(|job| !job.should_fail);
    queue.assert_pushed_where::<DemoJob>(|job| job.should_fail);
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
async fn the_error_button_answers_with_a_server_error(app: Application) {
    app.post("/demo/failures").await.assert_server_error();
}

#[laravel::test]
async fn the_log_button_comes_back_to_the_page(app: Application) {
    app.post("/demo/log-entries").from("/").await.assert_redirect_back();
}

#[laravel::test]
async fn the_scheduler_records_each_run(app: Application) -> laravel::Result<()> {
    app::console::record_heartbeat().await?;

    app.assert_database_count("demo_events", 1).await;
    app.get("/").await.assert_inertia().equals("heartbeats", 1);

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
async fn the_storage_button_writes_a_readable_time(app: Application) {
    app.post("/demo/storage-notes").from("/").await.assert_redirect_back();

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
}

fn app_with_storage() -> Application {
    app::testing::configure()
        .with_envs([("FILESYSTEM_DISK", "s3"), ("AWS_BUCKET", "demo-bucket")])
        .create()
}

#[laravel::test]
async fn the_bucket_card_says_storage_is_not_set_up(app: Application) {
    app.get("/").await.assert_inertia().equals("bucket.is_set_up", false);
    app.post("/demo/bucket-notes").from("/").await.assert_redirect_back();
}

#[laravel::test(app = app_with_storage)]
async fn the_bucket_button_writes_to_the_s3_disk(app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("s3")?;

    app.post("/demo/bucket-notes").from("/").await.assert_redirect_back();

    disk.assert_exists("demo/notes.txt").await;
    let summary = app::http::handlers::bucket_notes::summary().await;
    assert!(summary.is_set_up);
    assert_eq!(summary.bucket.as_deref(), Some("demo-bucket"));
    assert_eq!(summary.lines, 1);
    assert!(summary.problem.is_none());

    Ok(())
}
