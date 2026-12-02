use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_can_register(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse-battery-9X!"),
            ("password_confirmation", "correct-horse-battery-9X!"),
        ])
        .await;

    response.assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("user was created");
    response.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Ada"),
            ("email", existing.email.as_str()),
            ("password", "correct-horse-battery-9X!"),
            ("password_confirmation", "correct-horse-battery-9X!"),
        ])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_user_can_log_in_and_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}
