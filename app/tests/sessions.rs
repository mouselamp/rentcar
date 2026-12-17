use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/login");
}

#[laravel::test]
async fn login_with_uppercase_username_succeeds(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "admin" }).await?;
    app.post("/login")
        .form([("username", "ADMIN"), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    let updated = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert_eq!(updated.count_login, 1);
    assert!(updated.last_login.is_some());
    Ok(())
}

#[laravel::test]
async fn wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/login")
        .from("/login")
        .form([("username", user.username.as_str()), ("password", "wrong")])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors.username", "Username atau password salah.");
    Ok(())
}

#[laravel::test]
async fn inactive_user_cannot_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().inactive().create().await?;
    app.post("/login")
        .from("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals(
            "errors.username",
            "Akun Anda non-aktif. Hubungi admin untuk mengaktifkannya.",
        );
    Ok(())
}

#[laravel::test]
async fn deactivated_user_loses_session(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);
    update!(user { is_active: false }).await?;
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/banks").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn logged_in_user_visiting_login_goes_home(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/login").acting_as(&user).await.assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn login_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("username", user.username.as_str()), ("password", "wrong")])
            .await
            .assert_redirect_back_with_errors(&["username"])
            .assert_guest();
    }
    app.post("/login")
        .from("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals(
            "errors.username",
            "Terlalu banyak percobaan masuk. Coba lagi dalam 1 menit.",
        );
    Ok(())
}

#[laravel::test]
async fn unknown_url_renders_the_error_page(app: Application) {
    app.get("/tidak-ada")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("errors/show")
        .equals("error.status", 404);
}

#[laravel::test]
async fn shared_props_expose_username_but_not_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.username", user.username)
        .missing("auth.user.password");
    Ok(())
}
