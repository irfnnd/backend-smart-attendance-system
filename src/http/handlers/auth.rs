use laravel::auth::{Auth, Authenticated, PersonalAccessToken};
use laravel::hash::Password;
use laravel::http::NoContent;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::http::handlers::admin;
use crate::models::User;

fn user_payload(user: &User) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "role": user.role,
    })
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct ApiLoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[validate(required, max_length(255))]
    device_name: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(
    auth: Auth<User>,
    Valid(form): Valid<LoginForm>,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => "Email atau password tidak sesuai.");
    };

    if !user.is_active {
        invalid!(email => "Akun Anda tidak aktif. Hubungi administrator.");
    }

    if !user.is_admin() {
        invalid!(email => "Akun ini tidak memiliki akses ke dashboard admin.");
    }

    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(admin::dashboard::index, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

pub async fn api_login(
    auth: Auth<User>,
    Valid(form): Valid<ApiLoginForm>,
) -> laravel::Result<Json<Value>> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => "Email atau password tidak sesuai.");
    };

    if !user.is_active {
        invalid!(email => "Akun Anda tidak aktif. Hubungi administrator.");
    }

    let token = PersonalAccessToken::create(&user, &form.device_name)
        .expires_in(30.days())
        .await?;

    Ok(Json(json!({
        "data": {
            "token": token.plain_text(),
            "token_type": "Bearer",
            "expires_at": token.token().expires_at,
            "user": user_payload(&user),
        }
    })))
}

pub async fn api_logout(auth: Auth<User>) -> laravel::Result<NoContent> {
    let token = auth.token().await?.or_abort(401)?;

    token.revoke().await?;

    Ok(NoContent)
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "data": user_payload(&user) }))
}
