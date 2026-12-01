use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::LimitBody;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, same_origin, security_headers};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/healthz");
        })
        .with_middleware(|middleware, _| {
            // Titles cap at 200 characters, so 32 KB is generous...
            middleware.append(security_headers).append(LimitBody::bytes(32 * 1024));

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });

            middleware.api(|api| {
                api.prepend(same_origin);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
