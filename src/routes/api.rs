use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::auth;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1/auth").group(|route| {
        route.post("/login", auth::api_login);
        route.post("/logout", auth::api_logout).middleware(Authenticate);
        route.get("/me", auth::me).middleware(Authenticate);
    });
}
