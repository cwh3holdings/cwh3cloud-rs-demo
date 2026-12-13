use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_says_coming_soon(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("ComingSoon");
}
