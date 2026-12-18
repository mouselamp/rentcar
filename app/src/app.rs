use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::Redirect;
use laravel::{Application, inertia};
use spatie_pdf::drivers::GotenbergDriver;
use spatie_pdf::{PdfBuilder, PdfFactory, service_provider};

use crate::config::rentcar::Rentcar;
use crate::http::middleware::{HandleInertiaRequests, query_profile};
use crate::models::ActiveUsers;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    // Gotenberg renders the PDF exports; the URL is only read when a PDF is actually requested.
    let gotenberg = std::env::var("GOTENBERG_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_owned());
    let pdf = PdfFactory::new(PdfBuilder::new(GotenbergDriver::new(gotenberg)));

    Application::configure()
        .with_providers(move |providers| {
            providers.add(service_provider(pdf.clone()));
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<ActiveUsers>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .booted(async |app| {
            if app
                .config()
                .get::<Rentcar>()
                .is_some_and(Rentcar::benchmark_profile_enabled)
            {
                query_profile::listen();
            }
        })
        .with_middleware(|middleware, config| {
            if config.get::<Rentcar>().is_some_and(Rentcar::benchmark_profile_enabled) {
                middleware.append(query_profile::query_profile);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            errors.render(|_: &TokenMismatch, request, _| {
                request.header("X-Inertia").map(|_| {
                    Redirect::back()
                        .status(303)
                        .with("status", "Sesi Anda berakhir. Silakan masuk lagi.")
                })
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
