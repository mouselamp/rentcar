use app::models::{Booking, Manufacture, User, Variant, Vehicle, VehicleType};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde_json::json;

/// 2026-12-17 10:00 in Jakarta.
const NOW: &str = "2026-12-17T03:00:00Z";

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

fn travel(app: &Application, at: &str) {
    app.travel_to(at.parse::<Timestamp>().unwrap());
}

async fn variant() -> laravel::Result<Variant> {
    let brand = create!(Manufacture::factory() { name: "Arunika" }).await?;
    create!(Variant::factory() { name: "Raya", manufacture: &brand }).await
}

/// A vehicle whose STNK is far in the future; `kir` and `insurance_end` are optional.
async fn car(
    variant: &Variant,
    plate: &str,
    kir: Option<&str>,
    insurance_end: Option<&str>,
) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() {
        plate: plate,
        variant: variant,
        registration_expired: date("2030-01-01"),
        kir_expired: kir.map(date),
        end_date: insurance_end.map(date),
    })
    .await
}

#[laravel::test]
async fn report_requires_login(app: Application) {
    app.get("/reports/vehicle-status").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn report_lists_vehicles_by_plate_25_per_page(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    for number in (1..=26).rev() {
        car(&v, &format!("B {number:04} ZQ"), None, None).await?;
    }

    app.get("/reports/vehicle-status")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("reports/vehicle-status")
        .has_count("rows.data", 25)
        .equals("rows.total", 26)
        .equals("rows.per_page", 25)
        .equals("rows.data.0.plate", "B 0001 ZQ")
        .equals("rows.data.24.plate", "B 0025 ZQ")
        .equals("today", "2026-12-17");
    Ok(())
}

#[laravel::test]
async fn report_excludes_soft_deleted_vehicles(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    car(&v, "B 0001 ZQ", None, None).await?;
    let mut gone = car(&v, "B 0002 ZQ", None, None).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/reports/vehicle-status")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.total", 1)
        .equals("rows.data.0.plate", "B 0001 ZQ");
    Ok(())
}

#[laravel::test]
async fn report_filters_by_status_type_and_brand(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let kind = create!(VehicleType::factory() { name: "MPV" }).await?;
    let other_brand = create!(Manufacture::factory() { name: "Cakra" }).await?;
    let other_variant = create!(Variant::factory() { name: "Laras", manufacture: &other_brand }).await?;
    let v = variant().await?;

    create!(Vehicle::factory() { plate: "B 0001 ZQ", variant: &v, vehicle_type_id: kind.id, registration_expired: date("2030-01-01") }).await?;
    create!(Vehicle::factory() { plate: "B 0002 ZQ", variant: &v, vehicle_type_id: kind.id, is_active: false, inactive_reason: "Servis", registration_expired: date("2030-01-01") }).await?;
    create!(Vehicle::factory() { plate: "B 0003 ZQ", variant: &other_variant, registration_expired: date("2030-01-01") }).await?;

    app.get("/reports/vehicle-status?status=active")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.total", 2)
        .equals("filters.status", "active");
    app.get("/reports/vehicle-status?status=inactive")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.total", 1)
        .equals("rows.data.0.plate", "B 0002 ZQ")
        .equals("rows.data.0.inactive_reason", "Servis");
    app.get(format!("/reports/vehicle-status?vehicle_type_id={}", kind.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.total", 2);
    app.get(format!(
        "/reports/vehicle-status?manufacture_id={}&status=active",
        other_brand.id
    ))
    .acting_as(&user)
    .await
    .assert_inertia()
    .equals("rows.total", 1)
    .equals("rows.data.0.plate", "B 0003 ZQ")
    .equals("rows.data.0.brand", "Cakra");
    Ok(())
}

#[laravel::test]
async fn warning_filter_includes_expired_and_due_within_n_days(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    // today = 2026-12-17; today+60 = 2027-02-15; today+61 = 2027-02-16.
    create!(Vehicle::factory() { plate: "B 0001 ZQ", variant: &v, registration_expired: date("2026-12-07") }).await?;
    create!(Vehicle::factory() { plate: "B 0002 ZQ", variant: &v, registration_expired: date("2027-02-15") }).await?;
    create!(Vehicle::factory() { plate: "B 0003 ZQ", variant: &v, registration_expired: date("2027-02-16") }).await?;
    car(&v, "B 0004 ZQ", Some("2027-02-15"), None).await?;
    car(&v, "B 0005 ZQ", None, Some("2027-02-15")).await?;
    car(&v, "B 0006 ZQ", Some("2027-02-16"), Some("2027-02-16")).await?;
    car(&v, "B 0007 ZQ", None, None).await?;

    let response = app
        .get("/reports/vehicle-status?warning_days=60")
        .acting_as(&user)
        .await;
    response
        .assert_inertia()
        .equals("filters.warning_days", 60)
        .equals("rows.total", 4)
        .equals("rows.data.0.plate", "B 0001 ZQ")
        .equals("rows.data.1.plate", "B 0002 ZQ")
        .equals("rows.data.2.plate", "B 0004 ZQ")
        .equals("rows.data.3.plate", "B 0005 ZQ");
    Ok(())
}

#[laravel::test]
async fn warning_filter_uses_the_jakarta_date(app: Application) -> laravel::Result<()> {
    // 18:00 UTC on 31 December is 01:00 on 1 January in Jakarta, so the limit is 2027-01-31 rather than 2027-01-30.
    travel(&app, "2026-12-31T18:00:00Z");
    let user = User::factory().create().await?;
    let v = variant().await?;
    car(&v, "B 0001 ZQ", Some("2027-01-31"), None).await?;
    car(&v, "B 0002 ZQ", Some("2027-02-01"), None).await?;

    app.get("/reports/vehicle-status?warning_days=30")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("today", "2027-01-01")
        .equals("rows.total", 1)
        .equals("rows.data.0.plate", "B 0001 ZQ");
    Ok(())
}

#[laravel::test]
async fn booking_count_uses_an_inclusive_period_and_skips_deleted_bookings(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    let busy = car(&v, "B 0001 ZQ", None, None).await?;
    car(&v, "B 0002 ZQ", None, None).await?;
    for day in ["2026-06-01", "2026-06-30", "2026-07-01", "2026-05-31"] {
        create!(Booking::factory() { vehicle: &busy, booking_at: date(day) }).await?;
    }
    let mut gone = create!(Booking::factory() { vehicle: &busy, booking_at: date("2026-06-15") }).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/reports/vehicle-status?period_start=2026-06-01&period_end=2026-06-30")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.total", 2)
        .equals("rows.data.0.booking_count", 2)
        .equals("rows.data.1.booking_count", 0)
        .equals("filters.period_start", "2026-06-01")
        .equals("filters.period_end", "2026-06-30");
    Ok(())
}

#[laravel::test]
async fn booking_count_ignores_an_incomplete_period(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    let busy = car(&v, "B 0001 ZQ", None, None).await?;
    for day in ["2026-06-01", "2026-09-10", "2025-01-01"] {
        create!(Booking::factory() { vehicle: &busy, booking_at: date(day) }).await?;
    }

    app.get("/reports/vehicle-status?period_start=2026-06-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rows.data.0.booking_count", 3);
    Ok(())
}

#[laravel::test]
async fn report_ignores_invalid_filter_values(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = variant().await?;
    car(&v, "B 0001 ZQ", None, None).await?;

    app.get("/reports/vehicle-status?warning_days=45&status=xyz&period_start=bukan-tanggal")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "filters",
            json!({
                "status": null, "vehicle_type_id": null, "manufacture_id": null,
                "warning_days": null, "period_start": null, "period_end": null
            }),
        )
        .equals("rows.total", 1);
    Ok(())
}
