use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType};
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .icon(Icon::new("/favicon.ico").sizes("32x32"))
                    .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
                    .apple_touch_icon(Icon::new("/apple-touch-icon.png").sizes("180x180")),
            );
        })
        .with_errors(|errors, _| {
            errors.render(|_: &TooManyAttempts, request, _| {
                // A button on the demo page says so in its own card, instead of leaving the page.
                (request.header("X-Inertia").is_some() && request.path().starts_with("/demo/")).then(|| {
                    Redirect::back().status(303).with(
                        "status",
                        "That was a lot of button presses. Wait a minute, then try again.",
                    )
                })
            });
        })
        .with_middleware(|middleware, _| {
            // Caddy runs on the same server and forwards each request over loopback.
            middleware.trust_proxies(["127.0.0.1/32", "::1/128"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
