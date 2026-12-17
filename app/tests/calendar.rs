use app::support::calendar::{resolve, today};
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

#[test]
fn resolve_uses_jakarta_date() {
    let now: ZonedDateTime = "2026-12-31T18:00:00Z[UTC]".parse().unwrap();
    assert_eq!(resolve(None, &now).unwrap().to_string(), "2027-01-01");
}

#[test]
fn resolve_prefers_reference_date() {
    let now: ZonedDateTime = "2026-12-31T18:00:00Z[UTC]".parse().unwrap();
    assert_eq!(resolve(Some("2026-12-01"), &now).unwrap().to_string(), "2026-12-01");
}

#[laravel::test]
async fn today_follows_the_travelled_clock(app: Application) -> laravel::Result<()> {
    let now: ZonedDateTime = "2026-12-31T18:00:00Z[UTC]".parse().unwrap();
    app.travel_to(now);
    assert_eq!(today()?.to_string(), "2027-01-01");
    Ok(())
}
