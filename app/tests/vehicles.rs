use app::models::{Manufacture, User, Variant, Vehicle, VehicleType};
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
