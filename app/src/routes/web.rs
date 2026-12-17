use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, passwords, profile, sessions};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.post("/logout", sessions::destroy);
        route.get("/profile", profile::edit);
        route.put("/profile/password", passwords::update);
        // The Bank list is registered here once its handler is ready.
        route.get("/banks", async || laravel::abort(404));
    });

    route.fallback(async || laravel::abort(404));
}
