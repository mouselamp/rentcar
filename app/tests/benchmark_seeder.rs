use app::models::{Bank, User, Vehicle};
use app::seeders::{
    self,
    benchmark::{BENCH, BENCH_REFERENCE_DATE, Volumes, fill, plan},
};
use laravel::testing::prelude::*;
use laravel::time::{Span, civil::Date};

fn reference() -> Date {
    BENCH_REFERENCE_DATE.parse().unwrap()
}

#[laravel::test]
async fn fill_creates_the_requested_volumes(app: Application) -> laravel::Result<()> {
    let small = Volumes {
        banks: 3,
        manufactures: 2,
        variants: 4,
        types: 2,
        insurances: 2,
        insurance_types: 1,
        vehicles: 10,
        bookings: 50,
    };
    fill(&small, reference()).await?;
    for (table, count) in [
        ("banks", 3),
        ("manufactures", 2),
        ("variants", 4),
        ("vehicle_types", 2),
        ("insurances", 2),
        ("insurance_types", 1),
        ("vehicles", 10),
        ("bookings", 50),
        ("core_user", 1),
    ] {
        app.assert_database_count(table, count).await;
    }
    let admin = User::query().filter(User::username.eq("admin")).first_or_fail().await?;
    assert!(admin.is_active);
    assert!(laravel::hash::check("password", &admin.password).await);
    assert_eq!(Bank::next_code().await?, "BNK000004");
    assert_eq!(Vehicle::next_code().await?, "VHC000011");
    Ok(())
}

#[test]
fn plan_is_identical_on_every_run() {
    let first = plan(&BENCH, reference());
    let second = plan(&BENCH, reference());
    assert_eq!(first.banks.len(), 500);
    assert_eq!(
        first
            .banks
            .iter()
            .filter(|bank| bank.name.contains("Sejahtera"))
            .count(),
        50
    );
    assert_eq!(first.vehicles.len(), 10_000);
    assert_eq!(first.bookings.len(), 200_000);
    assert_eq!(first.vehicles.iter().filter(|v| v.deleted).count(), 100);
    assert_eq!(first.bookings.iter().filter(|b| b.deleted).count(), 2_000);
    assert_eq!(first.vehicles.iter().filter(|v| v.is_active).count(), 9_000);
    assert_eq!(first.vehicles.iter().filter(|v| v.kir_expired.is_some()).count(), 8_000);
    assert_eq!(first.vehicles.iter().filter(|v| v.end_date.is_some()).count(), 8_500);
    assert!(first == second, "the same seed must reproduce every row");
}

#[test]
fn booking_dates_stay_inside_the_reference_year() {
    let end = reference();
    let start = end.checked_sub(Span::new().days(365)).unwrap();
    let data = plan(&BENCH, end);
    assert!(data.bookings.iter().all(|b| (start..end).contains(&b.booking_at)));
    assert_eq!(data.bookings.iter().map(|b| b.booking_at).min(), Some(start));
    assert_eq!(
        data.bookings.iter().map(|b| b.booking_at).max(),
        Some(end.yesterday().unwrap())
    );
}

#[laravel::test]
async fn benchmark_seeder_refuses_other_databases(app: Application) {
    let error = seeders::benchmark().await.expect_err("must reject a test database");
    assert!(error.to_string().contains("rentcar_bench"));
    app.assert_database_count("core_user", 0).await;
    app.assert_database_count("vehicles", 0).await;
}
