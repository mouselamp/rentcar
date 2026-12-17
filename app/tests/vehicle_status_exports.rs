use app::models::{Manufacture, User, Variant, Vehicle};
use app::reports::vehicle_status::{EXPORT_HEADERS, VehicleStatusRow, write_xlsx};
use laravel::db::{self, values};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use spatie_pdf::testing::{FakeDriver, PdfFake};
use spatie_pdf::{PdfBuilder, PdfFactory};
use spatie_simple_excel::{SimpleExcelReader, Value};

/// 2026-12-17 10:00 in Jakarta.
const NOW: &str = "2026-12-17T03:00:00Z";

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

fn travel(app: &Application) {
    app.travel_to(NOW.parse::<Timestamp>().unwrap());
}

async fn variant() -> laravel::Result<Variant> {
    let brand = create!(Manufacture::factory() { name: "Arunika" }).await?;
    create!(Variant::factory() { name: "Raya", manufacture: &brand }).await
}

async fn car(variant: &Variant, plate: &str) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() { plate: plate, variant: variant, registration_expired: date("2030-01-01") }).await
}

fn fake_pdf(app: &Application) -> PdfFake {
    let fake = PdfFake::default();
    app.swap(PdfFactory::new(PdfBuilder::new(FakeDriver).fake(&fake)));
    fake
}

#[laravel::test]
async fn xlsx_writer_keeps_text_dates_and_numbers_typed() -> laravel::Result<()> {
    let row = VehicleStatusRow {
        id: 1,
        plate: "B 1234 ZQ".into(),
        vehicle_type: Some("MPV".into()),
        brand: "Arunika".into(),
        variant: "Raya".into(),
        is_active: true,
        inactive_reason: None,
        registration_number: "0012345".into(),
        registration_expired: date("2026-11-30"),
        kir_expired: None,
        polis_number: Some("0000789".into()),
        insurer: Some("Teduh Raya".into()),
        end_date: Some(date("2027-02-01")),
        last_km: Some(125_000),
        last_km_date: Some(date("2026-12-01")),
        booking_count: 7,
    };
    let path = std::env::temp_dir().join(format!("rentcar-status-{}.xlsx", std::process::id()));

    write_xlsx(&[row], &path)?;

    let reader = SimpleExcelReader::create(&path).unwrap();
    assert_eq!(reader.get_headers().unwrap().unwrap(), EXPORT_HEADERS);
    let rows: Vec<_> = reader.get_rows().unwrap().collect::<Result<_, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["Plat"], Value::String("B 1234 ZQ".into()));
    assert_eq!(row["No. STNK"], Value::String("0012345".into()));
    assert_eq!(row["No. polis"], Value::String("0000789".into()));
    assert_eq!(row["Status"], Value::String("Aktif".into()));
    assert!(matches!(row["No"], Value::Int(1) | Value::Float(_)));
    assert!(matches!(row["KM terakhir"], Value::Int(125_000)) || row["KM terakhir"] == Value::Float(125_000.0));
    assert!(matches!(row["Pemakaian"], Value::Int(7)) || row["Pemakaian"] == Value::Float(7.0));
    assert!(
        matches!(row["STNK expired"], Value::DateTime(_)),
        "STNK expired should be a date cell, got {:?}",
        row["STNK expired"]
    );
    assert!(!matches!(
        row["KIR expired"],
        Value::DateTime(_) | Value::Int(_) | Value::Float(_)
    ));
    std::fs::remove_file(&path)?;
    Ok(())
}

#[laravel::test]
async fn xlsx_export_downloads_every_filtered_row(app: Application) -> laravel::Result<()> {
    travel(&app);
    let user = User::factory().create().await?;
    let v = variant().await?;
    for number in 1..=30 {
        car(&v, &format!("B {number:04} ZQ")).await?;
    }

    app.get("/reports/vehicle-status/xlsx")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_download("status-armada-20261217.xlsx");
    Ok(())
}

#[laravel::test]
async fn pdf_export_renders_the_report_view_with_every_row(app: Application) -> laravel::Result<()> {
    travel(&app);
    let fake = fake_pdf(&app);
    let user = User::factory().create().await?;
    let v = variant().await?;
    let plates: Vec<String> = (1..=30).map(|number| format!("B {number:04} ZQ")).collect();
    for plate in &plates {
        car(&v, plate).await?;
    }

    app.get("/reports/vehicle-status/pdf")
        .acting_as(&user)
        .await
        .assert_ok();

    fake.assert_view_is("pdfs.vehicle-status");
    let wanted: Vec<&str> = plates.iter().map(String::as_str).collect();
    fake.assert_see(&wanted);
    fake.assert_responded_with_pdf(|pdf| pdf.download && pdf.document.name == "status-armada-20261217.pdf");
    Ok(())
}

#[laravel::test]
async fn pdf_export_refuses_more_than_the_row_limit(app: Application) -> laravel::Result<()> {
    travel(&app);
    let fake = fake_pdf(&app);
    let user = User::factory().create().await?;
    let v = variant().await?;
    let rows: Vec<_> = (1..=1_001)
        .map(|number| {
            values! {
                code: format!("TVHC{number:06}"),
                plate: format!("B {number:04} ZQ"),
                ownership: "private",
                manufacture_id: v.manufacture_id,
                variant_id: v.id,
                registration_number: format!("REG-{number}"),
                registration_name: "Pemilik",
                registration_expired: date("2030-01-01"),
            }
        })
        .collect();
    for chunk in rows.chunks(500) {
        db::table("vehicles").insert(chunk.to_vec()).await?;
    }

    let refused = app
        .get("/reports/vehicle-status/pdf")
        .acting_as(&user)
        .from("/reports/vehicle-status")
        .await;
    refused.assert_redirect_back();
    fake.assert_not_queued();
    assert!(fake.records().is_empty(), "no PDF may be rendered above the limit");

    app.get("/reports/vehicle-status")
        .with_cookies_from(&refused)
        .acting_as(&user)
        .await
        .assert_inertia()
        .flash(
            "error",
            "PDF dibatasi 1.000 baris; hasil filter ini 1001 baris. Persempit filter atau unduh XLSX.",
        );

    // The spreadsheet has no application limit.
    app.get("/reports/vehicle-status/xlsx")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_download("status-armada-20261217.xlsx");
    Ok(())
}

#[laravel::test]
async fn exports_require_login(app: Application) {
    app.get("/reports/vehicle-status/pdf")
        .await
        .assert_redirect_to("/login");
    app.get("/reports/vehicle-status/xlsx")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn exports_exclude_soft_deleted_vehicles(app: Application) -> laravel::Result<()> {
    travel(&app);
    let fake = fake_pdf(&app);
    let user = User::factory().create().await?;
    let v = variant().await?;
    car(&v, "B 0001 ZQ").await?;
    let mut gone = car(&v, "B 0002 ZQ").await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/reports/vehicle-status/pdf")
        .acting_as(&user)
        .await
        .assert_ok();

    fake.assert_see(&["B 0001 ZQ"]);
    fake.assert_dont_see("B 0002 ZQ");
    Ok(())
}
