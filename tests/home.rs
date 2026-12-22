use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_shows_the_demo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Demo")
        .equals("visits", 0)
        .equals("queue.waiting", 0)
        .equals("queue.failed", 0)
        .has("storage.lines");

    Ok(())
}

#[laravel::test]
async fn the_home_page_links_the_demo_icons(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_head()
        .link("icon", "/favicon.ico")
        .link("icon", "/favicon.svg")
        .link("apple-touch-icon", "/apple-touch-icon.png");

    Ok(())
}
