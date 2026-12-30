use laravel::testing::prelude::*;

use app::models::User;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

async fn employee() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn guests_are_redirected_to_the_login_page_from_admin(app: Application) {
    app.get("/admin").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_can_see_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login")
        .equals("auth.user", serde_json::Value::Null);
}

#[laravel::test]
async fn active_admin_can_log_in(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let login = app
        .post("/login")
        .form([
            ("email", admin.email.as_str()),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await;

    login.assert_redirect_to("/admin").assert_authenticated_as(&admin);

    app.get("/admin")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("auth.user.id", admin.id)
        .equals("auth.user.email", admin.email.clone())
        .equals("auth.user.role", "admin");

    Ok(())
}

#[laravel::test]
async fn wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/login")
        .form([("email", admin.email.as_str()), ("password", "salah-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn inactive_admin_cannot_log_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().inactive().create().await?;

    app.post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn non_admin_employee_cannot_log_in_web(app: Application) -> laravel::Result<()> {
    let employee = employee().await?;

    app.post("/login")
        .form([("email", employee.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn authenticated_admin_is_redirected_away_from_login(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/login")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn admin_can_log_out(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/logout").acting_as(&admin).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn employees_are_forbidden_from_admin_pages(app: Application) -> laravel::Result<()> {
    let employee = employee().await?;

    app.get("/admin").acting_as(&employee).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn inactive_admin_is_forbidden_from_admin_pages(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().inactive().create().await?;

    app.get("/admin").acting_as(&admin).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn api_login_me_and_logout_flow(app: Application) -> laravel::Result<()> {
    let employee = employee().await?;

    let response = app
        .post("/api/v1/auth/login")
        .json(json!({
            "email": employee.email,
            "password": "password",
            "device_name": "Pixel Test",
        }))
        .await;

    response
        .assert_ok()
        .assert_json_path("data.token_type", "Bearer")
        .assert_json_path("data.user.email", employee.email.clone())
        .assert_json_path("data.user.role", "employee")
        .assert_json_missing_path("data.user.password");

    let token = response.json()["data"]["token"]
        .as_str()
        .expect("token should be present")
        .to_string();

    assert!(token.starts_with("sai_"));

    app.get("/api/v1/auth/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.id", employee.id);

    app.post("/api/v1/auth/logout")
        .token(&token)
        .await
        .assert_no_content();

    app.get("/api/v1/auth/me")
        .token(&token)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn api_login_rejects_inactive_users(app: Application) -> laravel::Result<()> {
    let employee = User::factory().inactive().create().await?;

    app.post("/api/v1/auth/login")
        .json(json!({
            "email": employee.email,
            "password": "password",
            "device_name": "Pixel Test",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn api_login_validates_input(app: Application) {
    app.post("/api/v1/auth/login")
        .json(json!({ "email": "bukan-email", "password": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["email", "password", "device_name"]);
}

#[laravel::test]
async fn api_me_requires_a_token(app: Application) {
    app.get("/api/v1/auth/me").await.assert_unauthorized();
}
