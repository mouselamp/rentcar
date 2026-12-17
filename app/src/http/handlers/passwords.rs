use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required.message("Password lama wajib diisi."), current_password.message("Password lama salah."))]
    current_password: Password,
    #[validate(
        required.message("Password baru wajib diisi."),
        password(min = 8).message("Password minimal 8 karakter."),
        confirmed.message("Konfirmasi password tidak sama.")
    )]
    password: Password,
}

pub async fn update(
    auth: Auth<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    inertia.flash("success", "Password berhasil diubah.");
    Ok(Redirect::back())
}
