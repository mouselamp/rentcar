use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::User;

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    head::merge(Head::new().title("Profil"));
    inertia::render(
        "profile/edit",
        props! {
            profile => json!({
                "username": user.username,
                "email": user.email,
                "is_active": user.is_active,
                "count_login": user.count_login,
                "last_login": user.last_login,
            }),
        },
    )
}
