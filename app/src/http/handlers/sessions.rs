use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create(request: Request) -> Page {
    head::merge(Head::new().title("Masuk"));
    inertia::render(
        "auth/login",
        props! {
            username => request.old::<String>("username"),
        },
    )
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("Username wajib diisi."))]
    username: String,
    #[validate(required.message("Password wajib diisi."))]
    password: Password,
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}|{}", login.username, login.request().ip());
    let limit = Limit::per_minute(5);

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(username => "Terlalu banyak percobaan masuk. Coba lagi dalam 1 menit.");
    }

    let Some(mut user) = auth.validate(&login.username, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(username => "Username atau password salah.");
    };
    if !user.is_active {
        rate_limit::hit(&key, limit).await?;
        invalid!(username => "Akun Anda non-aktif. Hubungi admin untuk mengaktifkannya.");
    }

    auth.login(&user).await?;
    update!(user { count_login += 1, last_login: laravel::now() }).await?;
    rate_limit::clear(&key).await?;
    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(redirect!(create))
}
