use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const PASSWORD: &str = "a long enough password";

/// Runs `users:invite` and returns the email and token in the link it prints.
async fn invite(app: &Application, email: &str) -> (String, String) {
    let output = app
        .command_args(["users:invite", email])
        .await
        .assert_successful()
        .output()
        .to_owned();
    let (page, values) = output
        .lines()
        .find_map(|line| line.split_once('#'))
        .expect("the command prints a link with its token after a #");
    assert!(page.ends_with("/set-password"), "unexpected page: {page}");
    let (email, token) = values.split_once("&token=").expect("the link holds a token");
    let email = email.strip_prefix("email=").expect("the link holds an email");

    (email.replace("%40", "@"), token.to_owned())
}

fn new_password<'a>(email: &'a str, token: &'a str, password: &'a str) -> [(&'static str, &'a str); 4] {
    [
        ("email", email),
        ("token", token),
        ("password", password),
        ("password_confirmation", password),
    ]
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/api/version").await.assert_redirect_to("/login");
    app.get("/login").await.assert_ok().assert_inertia().component("Login");
}

#[laravel::test]
async fn guests_cant_use_any_button(app: Application) {
    let queue = laravel::queue::fake();

    for button in [
        "/demo/visits",
        "/demo/log-entries",
        "/demo/jobs",
        "/demo/jobs/failing",
        "/demo/storage-notes",
        "/demo/bucket-notes",
        "/demo/cdn-pictures",
        "/demo/emails",
        "/demo/live-updates",
        "/demo/failures",
    ] {
        app.post(button).await.assert_redirect_to("/login");
        app.post(button).json(json!({})).await.assert_status(401);
    }

    app.assert_database_count("demo_events", 0).await;
    queue.assert_nothing_pushed();
}

#[laravel::test]
async fn the_health_check_stays_public(app: Application) {
    app.get("/up").await.assert_ok();
}

#[laravel::test]
async fn nobody_can_register(app: Application) {
    app.get("/register").await.assert_status(404);
    app.post("/register").await.assert_status(404);
}

#[laravel::test]
async fn users_can_sign_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "carl@example.com", password: PASSWORD }).await?;

    let signed_in = app
        .post("/login")
        .form([("email", "CARL@example.com"), ("password", PASSWORD)])
        .await;
    signed_in.assert_redirect_to("/").assert_authenticated_as(&user);
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("signed_in_as", "carl@example.com");

    let signed_out = app.post("/logout").with_cookies_from(&signed_in).await;
    signed_out.assert_redirect_to("/login").assert_guest();
    app.get("/")
        .with_cookies_from(&signed_out)
        .await
        .assert_redirect_to("/login");
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_are_refused_then_limited(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "carl@example.com", password: PASSWORD }).await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", "carl@example.com"), ("password", "wrong")])
            .await
            .assert_redirect_back_with_errors(&["email"])
            .assert_guest();
    }

    app.post("/login")
        .form([("email", "carl@example.com"), ("password", PASSWORD)])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_invited_user_chooses_a_password_once(app: Application) {
    let (email, token) = invite(&app, "CARL@example.com").await;
    assert_eq!(email, "carl@example.com");
    app.get("/set-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("SetPassword");

    app.post("/set-password")
        .form(new_password(&email, &token, PASSWORD))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    app.post("/login")
        .form([("email", email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated();

    app.post("/set-password")
        .from("/set-password")
        .form(new_password(&email, &token, "another long password"))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
}

#[laravel::test]
async fn only_the_newest_link_works_and_only_for_its_own_account(app: Application) {
    let (carl, replaced) = invite(&app, "carl@example.com").await;
    let (_, newest) = invite(&app, "carl@example.com").await;
    let (_, someone_elses) = invite(&app, "sam@example.com").await;
    app.assert_database_count("users", 2).await;

    for token in [replaced.as_str(), someone_elses.as_str(), "guess"] {
        app.post("/set-password")
            .from("/set-password")
            .form(new_password(&carl, token, PASSWORD))
            .await
            .assert_redirect_back_with_errors(&["email"])
            .assert_guest();
    }

    app.post("/set-password")
        .form(new_password(&carl, &newest, PASSWORD))
        .await
        .assert_authenticated();
}

#[laravel::test]
async fn links_expire_and_short_passwords_are_refused(app: Application) {
    let (email, token) = invite(&app, "carl@example.com").await;

    app.post("/set-password")
        .from("/set-password")
        .form(new_password(&email, &token, "too short"))
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.travel(31.minutes());
    app.post("/set-password")
        .from("/set-password")
        .form(new_password(&email, &token, PASSWORD))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
}

#[laravel::test]
async fn inviting_something_that_isnt_an_email_fails(app: Application) {
    app.command("users:invite carl").await.assert_exit_code(1);

    app.assert_database_count("users", 0).await;
}
