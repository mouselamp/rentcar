use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn profile_requires_login(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
    app.put("/profile/password").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn profile_shows_account_info(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("profile/edit")
        .equals("profile.username", user.username)
        .equals("profile.count_login", 0)
        .missing("profile.password");
    Ok(())
}

#[laravel::test]
async fn password_change_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.put("/profile/password")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-demo-password"),
            ("password_confirmation", "new-demo-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"])
        .assert_invalid_messages(&[("current_password", "Password lama salah.")]);
    Ok(())
}

#[laravel::test]
async fn password_change_requires_a_matching_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.put("/profile/password")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-demo-password"),
            ("password_confirmation", "different-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_invalid_messages(&[("password", "Konfirmasi password tidak sama.")]);
    Ok(())
}

#[laravel::test]
async fn password_change_requires_eight_characters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.put("/profile/password")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("current_password", "password"),
            ("password", "1234567"),
            ("password_confirmation", "1234567"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_invalid_messages(&[("password", "Password minimal 8 karakter.")]);
    Ok(())
}

#[laravel::test]
async fn password_change_updates_the_hash_and_flashes_success(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);
    app.put("/profile/password")
        .with_cookies_from(&login)
        .from("/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-demo-password"),
            ("password_confirmation", "new-demo-password"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("success", "Password berhasil diubah.");

    let updated = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert!(laravel::hash::check("new-demo-password", &updated.password).await);
    assert!(!laravel::hash::check("password", &updated.password).await);
    Ok(())
}
