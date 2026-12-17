use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    banks, dashboard, passwords, profile, sessions, vehicle_status, vehicle_status_pdf, vehicle_status_xlsx, vehicles,
};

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
        resource!(banks);
        resource!(vehicles);
        route.get("/reports/vehicle-status", vehicle_status::index);
        route.get("/reports/vehicle-status/pdf", vehicle_status_pdf::show);
        route.get("/reports/vehicle-status/xlsx", vehicle_status_xlsx::show);
    });

    route.fallback(async || laravel::abort(404));
}
