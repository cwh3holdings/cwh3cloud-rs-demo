use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_shows_the_demo(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Demo")
        .equals("visits", 0)
        .equals("jobs_waiting", 0)
        .equals("jobs_failed", 0)
        .has("storage.lines");
}
