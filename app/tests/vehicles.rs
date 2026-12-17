use std::collections::BTreeMap;

use app::models::{Insurance, InsuranceType, Manufacture, User, Variant, Vehicle, VehicleType};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

async fn fleet(brand: &str, variant: &str) -> laravel::Result<Variant> {
    let brand = create!(Manufacture::factory() { name: brand }).await?;
    create!(Variant::factory() { name: variant, manufacture: &brand }).await
}

async fn vehicle(code: &str, plate: &str, fleet: &Variant) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() { code: code, plate: plate, variant: fleet }).await
}

#[laravel::test]
async fn vehicle_list_requires_login(app: Application) {
    app.get("/vehicles").await.assert_redirect_to("/login");
    app.delete("/vehicles/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn vehicle_list_shows_brand_variant_type_and_ownership(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    let kind = create!(VehicleType::factory() { name: "MPV" }).await?;
    let car = create!(Vehicle::factory() {
        code: "TVHC00001",
        plate: "B 1234 ZQ",
        variant: &fleet,
        vehicle_type_id: kind.id,
    })
    .await?;

    app.get("/vehicles")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("vehicles/index")
        .equals("vehicles.total", 1)
        .equals("vehicles.data.0.id", car.id)
        .equals("vehicles.data.0.code", "TVHC00001")
        .equals("vehicles.data.0.plate", "B 1234 ZQ")
        .equals("vehicles.data.0.brand", "Arunika")
        .equals("vehicles.data.0.variant", "Raya")
        .equals("vehicles.data.0.vehicle_type", "MPV")
        .equals("vehicles.data.0.ownership", "private")
        .equals("vehicles.data.0.is_active", true)
        .equals(
            "filters",
            json!({ "q": null, "sort": "code", "dir": "asc", "per_page": 15 }),
        );
    Ok(())
}

#[laravel::test]
async fn vehicle_list_excludes_soft_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    vehicle("TVHC00001", "B 0001 ZQ", &fleet).await?;
    vehicle("TVHC00002", "B 0002 ZQ", &fleet).await?;
    let mut gone = vehicle("TVHC00003", "B 0003 ZQ", &fleet).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/vehicles")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.total", 2);
    Ok(())
}

#[laravel::test]
async fn vehicle_list_searches_plate_and_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    vehicle("TVHC00001", "B 1111 AB", &fleet).await?;
    vehicle("TVHC00002", "D 2222 CD", &fleet).await?;

    app.get("/vehicles?q=b%201111")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.total", 1)
        .equals("vehicles.data.0.plate", "B 1111 AB");
    app.get("/vehicles?q=tvhc00002")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.total", 1)
        .equals("vehicles.data.0.plate", "D 2222 CD");
    app.get("/vehicles?q=%25")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.total", 0);
    Ok(())
}

#[laravel::test]
async fn vehicle_list_sorts_by_brand(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let zeta = fleet("Zeta Motor", "Raya").await?;
    let alfa = fleet("Alfa Auto", "Laras").await?;
    vehicle("TVHC00001", "B 0001 ZQ", &zeta).await?;
    vehicle("TVHC00002", "B 0002 ZQ", &alfa).await?;

    app.get("/vehicles?sort=brand")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.data.0.brand", "Alfa Auto")
        .equals("filters.sort", "brand");
    app.get("/vehicles?sort=brand&dir=desc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("vehicles.data.0.brand", "Zeta Motor");
    Ok(())
}

#[laravel::test]
async fn vehicle_list_ignores_invalid_query_values(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    vehicle("TVHC00001", "B 0001 ZQ", &fleet).await?;

    app.get("/vehicles?sort=premi&per_page=1000")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "filters",
            json!({ "q": null, "sort": "code", "dir": "asc", "per_page": 15 }),
        );
    app.get("/vehicles?page=999")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("vehicles.data", 0)
        .equals("vehicles.total", 1);
    Ok(())
}

#[laravel::test]
async fn deleting_a_vehicle_soft_deletes_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    let target = vehicle("TVHC00001", "B 0001 ZQ", &fleet).await?;

    app.delete(format!("/vehicles/{}", target.id))
        .acting_as(&user)
        .from("/vehicles")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("success", "Kendaraan TVHC00001 dihapus.")
        .equals("vehicles.total", 0);

    let stored = Vehicle::query()
        .filter(Vehicle::id.eq(target.id))
        .first_or_fail()
        .await?;
    assert!(stored.deleted_at.is_some());
    assert_eq!(stored.deleted_by, Some(user.id as i64));
    Ok(())
}

#[laravel::test]
async fn deleting_a_deleted_vehicle_returns_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fleet = fleet("Arunika", "Raya").await?;
    let mut gone = vehicle("TVHC00001", "B 0001 ZQ", &fleet).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.delete(format!("/vehicles/{}", gone.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    Ok(())
}

struct Catalog {
    brand: Manufacture,
    variant: Variant,
    kind: VehicleType,
    insurer: Insurance,
    cover: InsuranceType,
}

async fn catalog() -> laravel::Result<Catalog> {
    let brand = create!(Manufacture::factory() { name: "Arunika" }).await?;
    let variant = create!(Variant::factory() { name: "Raya", manufacture: &brand }).await?;
    let kind = create!(VehicleType::factory() { name: "MPV" }).await?;
    let insurer = create!(Insurance::factory() { name: "Teduh Raya" }).await?;
    let cover = create!(InsuranceType::factory() { name: "All Risk" }).await?;
    Ok(Catalog {
        brand,
        variant,
        kind,
        insurer,
        cover,
    })
}

/// A complete, valid submission with insurance switched off. `extra` replaces or adds fields.
fn form(c: &Catalog, extra: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut fields: BTreeMap<String, String> = [
        ("plate", "B 1234 ZQ".to_string()),
        ("ownership", "private".to_string()),
        ("manufacture_id", c.brand.id.to_string()),
        ("variant_id", c.variant.id.to_string()),
        ("vehicle_type_id", c.kind.id.to_string()),
        ("color", "Putih".to_string()),
        ("fuel_capacity", "45".to_string()),
        ("is_active", "true".to_string()),
        ("registration_number", "REG-0001".to_string()),
        ("registration_name", "Pemilik Contoh".to_string()),
        ("registration_expired", "2027-06-30".to_string()),
        ("kir_expired", "2027-01-31".to_string()),
        ("insurance_status", "false".to_string()),
        ("last_km", "12500".to_string()),
        ("last_km_date", "2026-12-01".to_string()),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value))
    .collect();
    for (key, value) in extra {
        fields.insert((*key).to_string(), (*value).to_string());
    }
    fields
}

fn insurance_fields(c: &Catalog) -> Vec<(&'static str, String)> {
    vec![
        ("insurance_status", "true".to_string()),
        ("insurance_id", c.insurer.id.to_string()),
        ("insurance_type_id", c.cover.id.to_string()),
        ("polis_number", "POL-0001".to_string()),
        ("start_date", "2026-12-01".to_string()),
        ("end_date", "2027-12-01".to_string()),
        ("premi", "1500000.50".to_string()),
    ]
}

#[laravel::test]
async fn vehicle_forms_require_login(app: Application) {
    app.get("/vehicles/create").await.assert_redirect_to("/login");
    app.post("/vehicles").await.assert_redirect_to("/login");
    app.get("/vehicles/1/edit").await.assert_redirect_to("/login");
    app.put("/vehicles/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn vehicle_form_offers_options(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut hidden_brand = create!(Manufacture::factory() { name: "Hapus Motor" }).await?;
    update!(hidden_brand {
        deleted_at: laravel::now()
    })
    .await?;
    let mut hidden_type = create!(VehicleType::factory() { name: "Hapus Tipe" }).await?;
    update!(hidden_type {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/vehicles/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("vehicles/form")
        .equals("vehicle", json!(null))
        .has_count("options.ownership", 3)
        .equals("options.ownership.0", json!({ "value": "private", "label": "Pribadi" }))
        .has_count("options.manufactures", 1)
        .equals("options.manufactures.0.label", "Arunika")
        .has_count("options.variants", 1)
        .equals("options.variants.0.manufacture_id", c.brand.id)
        .equals("options.variants.0.label", "Raya")
        .has_count("options.types", 1)
        .has_count("options.insurances", 1)
        .has_count("options.insuranceTypes", 1);
    Ok(())
}

#[laravel::test]
async fn storing_a_vehicle_generates_a_code_and_saves_every_field(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut fields = form(&c, &[("code", "HACKED"), ("registration_address", "Jl. Contoh No. 1")]);
    for (key, value) in insurance_fields(&c) {
        fields.insert(key.to_string(), value);
    }

    let saved = app
        .post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(&fields)
        .await;
    saved.assert_redirect_to("/vehicles");

    let stored = Vehicle::query()
        .filter(Vehicle::plate.eq("B 1234 ZQ"))
        .first_or_fail()
        .await?;
    assert!(stored.code.starts_with("VHC") && stored.code.len() == 9);
    assert!(stored.code[3..].chars().all(|c| c.is_ascii_digit()));
    assert_eq!(stored.created_by, Some(user.id as i64));
    assert_eq!(stored.manufacture_id, c.brand.id);
    assert_eq!(stored.variant_id, c.variant.id);
    assert_eq!(stored.vehicle_type_id, Some(c.kind.id));
    assert_eq!(stored.registration_expired.to_string(), "2027-06-30");
    assert_eq!(
        stored.kir_expired.map(|date| date.to_string()).as_deref(),
        Some("2027-01-31")
    );
    assert_eq!(stored.last_km, Some(12_500));
    assert_eq!(stored.fuel_capacity, Some(45));
    assert_eq!(stored.registration_address.as_deref(), Some("Jl. Contoh No. 1"));
    assert!(stored.is_active && stored.insurance_status);
    assert_eq!(stored.insurance_id, Some(c.insurer.id));
    assert_eq!(
        stored.premi.map(|premi| premi.to_string()).as_deref(),
        Some("1500000.50")
    );

    app.get("/vehicles")
        .with_cookies_from(&saved)
        .acting_as(&user)
        .await
        .assert_inertia()
        .flash("success", format!("Kendaraan {} disimpan.", stored.code));
    Ok(())
}

#[laravel::test]
async fn vehicle_required_fields_are_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(BTreeMap::<String, String>::new())
        .await
        .assert_redirect_back_with_errors(&[
            "plate",
            "ownership",
            "manufacture_id",
            "variant_id",
            "registration_number",
            "registration_name",
            "registration_expired",
        ])
        .assert_invalid_messages(&[
            ("plate", "Plat wajib diisi."),
            ("ownership", "Kepemilikan wajib diisi."),
            ("manufacture_id", "Merek wajib diisi."),
            ("variant_id", "Varian wajib diisi."),
            ("registration_number", "No. STNK wajib diisi."),
            ("registration_name", "Nama STNK wajib diisi."),
            ("registration_expired", "STNK expired wajib diisi."),
        ]);
    assert_eq!(Vehicle::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn vehicle_ownership_must_be_a_known_value(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("ownership", "boat")]))
        .await
        .assert_redirect_back_with_errors(&["ownership"])
        .assert_invalid_messages(&[("ownership", "Kepemilikan tidak valid.")]);
    Ok(())
}

#[laravel::test]
async fn inactive_vehicle_requires_a_reason(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("is_active", "false")]))
        .await
        .assert_redirect_back_with_errors(&["inactive_reason"])
        .assert_invalid_messages(&[("inactive_reason", "Alasan non-aktif wajib diisi bila status non-aktif.")]);

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("is_active", "false"), ("inactive_reason", "Dijual")]))
        .await
        .assert_redirect_to("/vehicles");
    let stored = Vehicle::query().first_or_fail().await?;
    assert!(!stored.is_active);
    assert_eq!(stored.inactive_reason.as_deref(), Some("Dijual"));
    Ok(())
}

#[laravel::test]
async fn active_insurance_requires_policy_fields(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("insurance_status", "true")]))
        .await
        .assert_redirect_back_with_errors(&[
            "insurance_id",
            "insurance_type_id",
            "polis_number",
            "start_date",
            "end_date",
            "premi",
        ])
        .assert_invalid_messages(&[
            ("insurance_id", "Perusahaan asuransi wajib diisi bila asuransi aktif."),
            ("insurance_type_id", "Jenis asuransi wajib diisi bila asuransi aktif."),
            ("polis_number", "No. polis wajib diisi bila asuransi aktif."),
            ("start_date", "Mulai wajib diisi bila asuransi aktif."),
            ("end_date", "Berakhir wajib diisi bila asuransi aktif."),
            ("premi", "Premi wajib diisi bila asuransi aktif."),
        ]);

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("insurance_status", "false")]))
        .await
        .assert_redirect_to("/vehicles");
    Ok(())
}

#[laravel::test]
async fn insurance_end_cannot_precede_start(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut fields = form(&c, &[]);
    for (key, value) in insurance_fields(&c) {
        fields.insert(key.to_string(), value);
    }
    fields.insert("start_date".into(), "2026-12-10".into());
    fields.insert("end_date".into(), "2026-12-01".into());

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(&fields)
        .await
        .assert_redirect_back_with_errors(&["end_date"])
        .assert_invalid_messages(&[("end_date", "Tanggal berakhir tidak boleh sebelum tanggal mulai.")]);
    Ok(())
}

#[laravel::test]
async fn variant_must_belong_to_the_selected_brand(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let other_brand = create!(Manufacture::factory() { name: "Cakra" }).await?;
    let other_variant = create!(Variant::factory() { name: "Laras", manufacture: &other_brand }).await?;

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("variant_id", &other_variant.id.to_string())]))
        .await
        .assert_redirect_back_with_errors(&["variant_id"])
        .assert_invalid_messages(&[("variant_id", "Varian tidak sesuai dengan merek yang dipilih.")]);
    assert_eq!(Vehicle::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn unknown_or_deleted_catalog_values_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("vehicle_type_id", "999999")]))
        .await
        .assert_redirect_back_with_errors(&["vehicle_type_id"])
        .assert_invalid_messages(&[("vehicle_type_id", "Tipe tidak ditemukan.")]);

    let mut gone = create!(VehicleType::factory() { name: "Lama" }).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(
            &c,
            &[("vehicle_type_id", &gone.id.to_string()), ("manufacture_id", "999999")],
        ))
        .await
        .assert_redirect_back_with_errors(&["vehicle_type_id", "manufacture_id"])
        .assert_invalid_messages(&[
            ("vehicle_type_id", "Tipe tidak ditemukan."),
            ("manufacture_id", "Merek tidak ditemukan."),
        ]);
    assert_eq!(Vehicle::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn invalid_dates_are_rejected_in_indonesian(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(
            &c,
            &[("registration_expired", "2027-02-31"), ("kir_expired", "bukan-tanggal")],
        ))
        .await
        .assert_redirect_back_with_errors(&["registration_expired", "kir_expired"])
        .assert_invalid_messages(&[
            ("registration_expired", "STNK expired harus tanggal yang valid."),
            ("kir_expired", "KIR expired harus tanggal yang valid."),
        ]);
    Ok(())
}

#[laravel::test]
async fn numeric_fields_reject_text_and_negatives(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(form(&c, &[("last_km", "-5"), ("fuel_capacity", "banyak")]))
        .await
        .assert_redirect_back_with_errors(&["last_km", "fuel_capacity"])
        .assert_invalid_messages(&[
            ("last_km", "KM terakhir tidak boleh negatif."),
            ("fuel_capacity", "Kapasitas BBM harus berupa angka."),
        ]);
    Ok(())
}

#[laravel::test]
async fn vehicle_edit_page_shows_the_vehicle(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let car = create!(Vehicle::factory() {
        code: "TVHC00001",
        plate: "B 1234 ZQ",
        variant: &c.variant,
        vehicle_type_id: c.kind.id,
        registration_expired: laravel::now().date(),
    })
    .await?;

    app.get(format!("/vehicles/{}/edit", car.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("vehicles/form")
        .equals("vehicle.id", car.id)
        .equals("vehicle.code", "TVHC00001")
        .equals("vehicle.plate", "B 1234 ZQ")
        .equals("vehicle.ownership", "private")
        .equals("vehicle.manufacture_id", c.brand.id)
        .equals("vehicle.variant_id", c.variant.id)
        .equals("vehicle.registration_expired", car.registration_expired.to_string())
        .equals("vehicle.is_active", true);
    Ok(())
}

#[laravel::test]
async fn updating_a_vehicle_records_the_editor_and_keeps_the_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let car = vehicle("TVHC00001", "B 0001 ZQ", &c.variant).await?;

    let saved = app
        .put(format!("/vehicles/{}", car.id))
        .acting_as(&user)
        .from(&format!("/vehicles/{}/edit", car.id))
        .form(form(&c, &[("plate", "B 9999 ZZ"), ("code", "HACKED")]))
        .await;
    saved.assert_redirect_to("/vehicles");

    let stored = Vehicle::query().filter(Vehicle::id.eq(car.id)).first_or_fail().await?;
    assert_eq!(stored.code, "TVHC00001");
    assert_eq!(stored.plate, "B 9999 ZZ");
    assert_eq!(stored.updated_by, Some(user.id as i64));
    app.get("/vehicles")
        .with_cookies_from(&saved)
        .acting_as(&user)
        .await
        .assert_inertia()
        .flash("success", "Kendaraan TVHC00001 diperbarui.");
    Ok(())
}

#[laravel::test]
async fn editing_or_updating_a_deleted_vehicle_returns_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut gone = vehicle("TVHC00001", "B 0001 ZQ", &c.variant).await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get(format!("/vehicles/{}/edit", gone.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.put(format!("/vehicles/{}", gone.id))
        .acting_as(&user)
        .form(form(&c, &[]))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn insurance_fields_are_cleared_when_insurance_is_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut fields = form(&c, &[]);
    for (key, value) in insurance_fields(&c) {
        fields.insert(key.to_string(), value);
    }
    fields.insert("insurance_status".into(), "false".into());

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(&fields)
        .await
        .assert_redirect_to("/vehicles");
    let stored = Vehicle::query().first_or_fail().await?;
    assert!(!stored.insurance_status);
    assert_eq!(stored.insurance_id, None);
    assert_eq!(stored.insurance_type_id, None);
    assert_eq!(stored.polis_number, None);
    assert_eq!(stored.start_date, None);
    assert_eq!(stored.end_date, None);
    assert_eq!(stored.premi, None);

    // Switching insurance off on an insured vehicle clears the old policy as well.
    let mut insured = form(&c, &[("plate", "B 7777 ZZ")]);
    for (key, value) in insurance_fields(&c) {
        insured.insert(key.to_string(), value);
    }
    app.post("/vehicles")
        .acting_as(&user)
        .form(&insured)
        .await
        .assert_redirect_to("/vehicles");
    let policy = Vehicle::query()
        .filter(Vehicle::plate.eq("B 7777 ZZ"))
        .first_or_fail()
        .await?;
    assert_eq!(policy.polis_number.as_deref(), Some("POL-0001"));
    fields.insert("plate".into(), "B 7777 ZZ".into());
    app.put(format!("/vehicles/{}", policy.id))
        .acting_as(&user)
        .from(&format!("/vehicles/{}/edit", policy.id))
        .form(&fields)
        .await
        .assert_redirect_to("/vehicles");
    let updated = Vehicle::query()
        .filter(Vehicle::id.eq(policy.id))
        .first_or_fail()
        .await?;
    assert_eq!(updated.polis_number, None);
    assert_eq!(updated.end_date, None);
    assert_eq!(updated.premi, None);
    Ok(())
}

#[laravel::test]
async fn oversized_premi_is_rejected_per_field_not_with_a_500(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let c = catalog().await?;
    let mut fields = form(&c, &[]);
    for (key, value) in insurance_fields(&c) {
        fields.insert(key.to_string(), value);
    }
    fields.insert("premi".into(), "100000000000000".into());

    app.post("/vehicles")
        .acting_as(&user)
        .from("/vehicles/create")
        .form(&fields)
        .await
        .assert_redirect_back_with_errors(&["premi"])
        .assert_invalid_messages(&[("premi", "Premi maksimal 9.999.999.999.999.")]);
    assert_eq!(Vehicle::query().count().await?, 0);
    Ok(())
}
