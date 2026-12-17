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

async fn brand_variant(name: &str) -> laravel::Result<Variant> {
    let brand = create!(Manufacture::factory() { name: name }).await?;
    create!(Variant::factory() { name: "Raya", manufacture: &brand }).await
}

/// A vehicle whose documents all expire far in the future unless a date is given.
async fn car(
    variant: &Variant,
    plate: &str,
    stnk: &str,
    kir: Option<&str>,
    insurance: Option<&str>,
) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() {
        plate: plate,
        variant: variant,
        registration_expired: date(stnk),
        kir_expired: kir.map(date),
        end_date: insurance.map(date),
    })
    .await
}

async fn book(vehicle: &Vehicle, day: &str) -> laravel::Result<Booking> {
    create!(Booking::factory() { vehicle: vehicle, booking_at: date(day) }).await
}

async fn page(app: &Application, user: &User) -> laravel::Result<()> {
    app.get("/")
        .acting_as(user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("dashboard");
    Ok(())
}

#[laravel::test]
async fn kpi_counts_active_inactive_and_total(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    car(&v, "B 0001 ZQ", "2030-01-01", None, None).await?;
    car(&v, "B 0002 ZQ", "2030-01-01", None, None).await?;
    create!(Vehicle::factory() { plate: "B 0003 ZQ", variant: &v, is_active: false, inactive_reason: "Servis", registration_expired: date("2030-01-01") }).await?;
    let mut gone = car(&v, "B 0004 ZQ", "2030-01-01", None, None).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    page(&app, &user).await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("today", "2026-12-17")
        .equals("kpi.vehicles", json!({ "active": 2, "total": 3 }))
        .equals("kpi.inactive", 1);
    Ok(())
}

#[laravel::test]
async fn kpi_counts_documents_due_soon_and_overdue(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    // STNK expired yesterday, KIR in 10 days, insurance far away.
    car(&v, "B 0001 ZQ", "2026-12-16", Some("2026-12-27"), Some("2028-01-01")).await?;
    // today and today+30 are both "due soon"; today+31 is not.
    car(&v, "B 0002 ZQ", "2026-12-17", Some("2027-01-16"), Some("2027-01-17")).await?;
    let mut gone = car(&v, "B 0003 ZQ", "2026-01-01", None, None).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("kpi.documents", json!({ "dueSoon": 3, "overdue": 1 }));
    Ok(())
}

#[laravel::test]
async fn kpi_compares_bookings_of_the_last_30_days_with_the_previous_30(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    let live = car(&v, "B 0001 ZQ", "2030-01-01", None, None).await?;
    // last 30 days = 2026-11-18..2026-12-17; previous 30 = 2026-10-19..2026-11-17.
    for day in ["2026-12-17", "2026-11-18", "2026-12-01"] {
        book(&live, day).await?;
    }
    for day in ["2026-11-17", "2026-10-19"] {
        book(&live, day).await?;
    }
    book(&live, "2026-10-18").await?;
    let mut deleted_booking = book(&live, "2026-12-10").await?;
    update!(deleted_booking {
        deleted_at: laravel::now()
    })
    .await?;
    let mut gone = car(&v, "B 0002 ZQ", "2030-01-01", None, None).await?;
    book(&gone, "2026-12-10").await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("kpi.bookings", json!({ "last30": 3, "previous30": 2 }));
    Ok(())
}

#[laravel::test]
async fn kpi_counts_active_vehicles_without_recent_bookings(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    let busy = car(&v, "B 0001 ZQ", "2030-01-01", None, None).await?;
    book(&busy, "2026-12-10").await?;
    let stale = car(&v, "B 0002 ZQ", "2030-01-01", None, None).await?;
    book(&stale, "2026-11-17").await?;
    car(&v, "B 0003 ZQ", "2030-01-01", None, None).await?;
    create!(Vehicle::factory() { plate: "B 0004 ZQ", variant: &v, is_active: false, inactive_reason: "Servis", registration_expired: date("2030-01-01") }).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("kpi.idle30", 2);
    Ok(())
}

#[laravel::test]
async fn bookings_by_month_covers_twelve_months_ending_this_month(app: Application) -> laravel::Result<()> {
    // 18:00 UTC on 31 December is already January in Jakarta.
    travel(&app, "2026-12-31T18:00:00Z");
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    let live = car(&v, "B 0001 ZQ", "2030-01-01", None, None).await?;
    for day in ["2027-01-01", "2026-12-31", "2026-12-02", "2026-02-01", "2026-01-31"] {
        book(&live, day).await?;
    }

    let response = app.get("/").acting_as(&user).await;
    response
        .assert_inertia()
        .equals("today", "2027-01-01")
        .has_count("bookingsByMonth", 12)
        .equals("bookingsByMonth.0", json!({ "month": "2026-02", "count": 1 }))
        .equals("bookingsByMonth.1", json!({ "month": "2026-03", "count": 0 }))
        .equals("bookingsByMonth.10", json!({ "month": "2026-12", "count": 2 }))
        .equals("bookingsByMonth.11", json!({ "month": "2027-01", "count": 1 }));
    Ok(())
}

#[laravel::test]
async fn brand_composition_folds_beyond_six_into_lainnya(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let kind = create!(VehicleType::factory() { name: "MPV" }).await?;
    let mut serial = 0;
    for (index, name) in ["Alfa", "Beta", "Cakra", "Dewa", "Elang", "Fajar", "Garuda", "Harimau"]
        .into_iter()
        .enumerate()
    {
        let v = brand_variant(name).await?;
        for _ in 0..(8 - index) {
            serial += 1;
            create!(Vehicle::factory() { plate: format!("B {serial:04} ZQ"), variant: &v, vehicle_type_id: kind.id, registration_expired: date("2030-01-01") }).await?;
        }
    }
    let v = brand_variant("Ikan").await?;
    create!(Vehicle::factory() { plate: "B 9999 ZQ", variant: &v, registration_expired: date("2030-01-01") }).await?;

    let response = app.get("/").acting_as(&user).await;
    let page = response.assert_inertia();
    page.has_count("composition.brand", 7)
        .equals("composition.brand.0", json!({ "label": "Alfa", "count": 8 }))
        .equals("composition.brand.5", json!({ "label": "Fajar", "count": 3 }))
        .equals("composition.brand.6", json!({ "label": "Lainnya", "count": 4 }))
        .equals("composition.type.0", json!({ "label": "MPV", "count": 36 }))
        .equals("composition.type.1", json!({ "label": "Tanpa tipe", "count": 1 }))
        .equals("composition.owner.0", json!({ "label": "Pribadi", "count": 37 }));
    Ok(())
}

#[laravel::test]
async fn expiry_schedule_counts_six_months_and_overdue(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    // Window: 2026-12 .. 2027-05. Dates before today are "overdue"; 2027-06 is outside the window.
    car(&v, "B 0001 ZQ", "2026-12-16", Some("2026-11-01"), None).await?;
    car(&v, "B 0002 ZQ", "2026-12-17", Some("2027-01-05"), Some("2026-12-30")).await?;
    car(&v, "B 0003 ZQ", "2027-05-31", Some("2027-06-01"), Some("2027-05-01")).await?;
    car(&v, "B 0004 ZQ", "2027-06-15", None, None).await?;
    let mut gone = car(&v, "B 0005 ZQ", "2026-12-20", None, None).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    let response = app.get("/").acting_as(&user).await;
    response
        .assert_inertia()
        .equals("expirySchedule.overdue", json!({ "stnk": 1, "kir": 1, "insurance": 0 }))
        .has_count("expirySchedule.months", 6)
        .equals(
            "expirySchedule.months.0",
            json!({ "month": "2026-12", "stnk": 1, "kir": 0, "insurance": 1 }),
        )
        .equals(
            "expirySchedule.months.1",
            json!({ "month": "2027-01", "stnk": 0, "kir": 1, "insurance": 0 }),
        )
        .equals(
            "expirySchedule.months.5",
            json!({ "month": "2027-05", "stnk": 1, "kir": 0, "insurance": 1 }),
        );
    Ok(())
}

#[laravel::test]
async fn nearest_expiring_lists_five_upcoming_documents(app: Application) -> laravel::Result<()> {
    travel(&app, NOW);
    let user = User::factory().create().await?;
    let v = brand_variant("Arunika").await?;
    let first = car(&v, "B 0002 ZQ", "2026-12-20", None, None).await?;
    car(&v, "B 0001 ZQ", "2026-12-18", None, Some("2026-12-20")).await?;
    car(&v, "B 0003 ZQ", "2026-12-01", Some("2026-12-25"), None).await?; // STNK already overdue: not listed
    car(&v, "B 0004 ZQ", "2027-03-01", Some("2027-03-02"), Some("2027-03-03")).await?;
    car(&v, "B 0005 ZQ", "2029-01-01", None, None).await?;

    let response = app.get("/").acting_as(&user).await;
    response
        .assert_inertia()
        .has_count("nearestExpiring", 5)
        .equals("nearestExpiring.0.plate", "B 0001 ZQ")
        .equals("nearestExpiring.0.document", "stnk")
        .equals("nearestExpiring.0.date", "2026-12-18")
        // Equal dates sort by plate.
        .equals("nearestExpiring.1.plate", "B 0001 ZQ")
        .equals("nearestExpiring.1.document", "insurance")
        .equals("nearestExpiring.2.plate", "B 0002 ZQ")
        .equals("nearestExpiring.2.vehicleId", first.id)
        .equals("nearestExpiring.3.plate", "B 0003 ZQ")
        .equals("nearestExpiring.3.document", "kir")
        .equals("nearestExpiring.4.plate", "B 0004 ZQ")
        .equals("nearestExpiring.4.document", "stnk");
    Ok(())
}
