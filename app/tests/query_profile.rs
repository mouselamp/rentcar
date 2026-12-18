use app::models::User;
use laravel::testing::prelude::*;

fn with_profile() -> Application {
    app::testing::configure().with_env("BENCH_PROFILE", "1").create()
}

fn without_profile() -> Application {
    app::testing::configure().with_env("BENCH_PROFILE", "0").create()
}

#[laravel::test(app = without_profile)]
async fn query_profile_headers_are_absent_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app.get("/banks").acting_as(&user).await;
    response.assert_ok();
    for name in ["X-Bench-Queries", "X-Bench-Db-Ms", "X-Bench-App-Ms"] {
        assert!(response.header(name).is_none());
    }
    Ok(())
}

#[laravel::test(app = with_profile)]
async fn query_profile_counts_queries_when_enabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app.get("/banks").acting_as(&user).await;
    response.assert_ok();
    let count: usize = response
        .header("X-Bench-Queries")
        .expect("profile query count")
        .parse()
        .unwrap();
    assert!(count >= 1);
    for name in ["X-Bench-Db-Ms", "X-Bench-App-Ms"] {
        let elapsed: f64 = response.header(name).expect("profile duration").parse().unwrap();
        assert!(elapsed.is_finite() && elapsed >= 0.0);
    }
    Ok(())
}
