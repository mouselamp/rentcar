use std::cell::Cell;
use std::time::{Duration, Instant};

use laravel::db;
use laravel::http::{Next, Request, Response, middleware};

#[derive(Clone, Copy, Default)]
struct Profile {
    queries: usize,
    database: Duration,
}

tokio::task_local! {
    static PROFILE: Cell<Profile>;
}

pub fn listen() {
    db::listen(|query| {
        let _ = PROFILE.try_with(|profile| {
            let mut current = profile.get();
            current.queries += 1;
            current.database += *query.elapsed;
            profile.set(current);
        });
    });
}

#[middleware]
pub async fn query_profile(request: Request, next: Next) -> Response {
    PROFILE
        .scope(Cell::new(Profile::default()), async {
            let started = Instant::now();
            let response = next.run(request).await;
            let profile = PROFILE.with(Cell::get);
            let app_time = started.elapsed().saturating_sub(profile.database);
            response
                .with_header("X-Bench-Queries", profile.queries.to_string())
                .with_header(
                    "X-Bench-Db-Ms",
                    format!("{:.3}", profile.database.as_secs_f64() * 1000.0),
                )
                .with_header("X-Bench-App-Ms", format!("{:.3}", app_time.as_secs_f64() * 1000.0))
        })
        .await
}
