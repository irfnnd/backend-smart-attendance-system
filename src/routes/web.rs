use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, welcome};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.post("/logout", auth::logout).middleware(Authenticate);

    route
        .prefix("/admin")
        .middleware(Authenticate)
        .middleware(ensure_admin)
        .group(|route| {
            route.get("/", admin::dashboard::index);
        });

    route.fallback(async || laravel::abort(404));
}
