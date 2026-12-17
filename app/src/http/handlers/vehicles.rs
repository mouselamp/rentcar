use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Ownership, User, Vehicle};
use crate::support::listing::{ListQuery, SortDir};

/// Sortable list keys and the columns they map to.
const SORTABLE: [(&str, &str); 7] = [
    ("code", "v.code"),
    ("plate", "v.plate"),
    ("brand", "m.name"),
    ("variant", "va.name"),
    ("vehicle_type", "t.name"),
    ("ownership", "v.ownership"),
    ("is_active", "v.is_active"),
];

#[derive(db::FromRow, Serialize)]
struct VehicleRow {
    id: i64,
    code: String,
    plate: String,
    brand: String,
    variant: String,
    vehicle_type: Option<String>,
    ownership: Ownership,
    is_active: bool,
}

pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Page> {
    let keys: Vec<&str> = SORTABLE.iter().map(|(key, _)| *key).collect();
    let filters = query.resolve(&keys, "code");
    let column = SORTABLE
        .iter()
        .find(|(key, _)| *key == filters.sort)
        .map_or("v.code", |(_, column)| *column);
    let ordering = match filters.dir {
        SortDir::Asc => col(column).asc(),
        SortDir::Desc => col(column).desc(),
    };

    let vehicles = db::table("vehicles as v")
        .join("manufactures as m", col("m.id").eq(col("v.manufacture_id")))
        .join("variants as va", col("va.id").eq(col("v.variant_id")))
        .left_join("vehicle_types as t", col("t.id").eq(col("v.vehicle_type_id")))
        .select([
            "v.id",
            "v.code",
            "v.plate",
            "m.name as brand",
            "va.name as variant",
            "t.name as vehicle_type",
            "v.ownership",
            "v.is_active",
        ])
        .filter(col("v.deleted_at").is_null())
        .filter(
            filters
                .q
                .as_deref()
                .map(|text| col("v.plate").contains(text) | col("v.code").contains(text)),
        )
        .order_by(ordering)
        .order_by(col("v.id").asc())
        .paginate::<VehicleRow>(filters.per_page)
        .await?
        .appends(&filters);

    head::merge(Head::new().title("Kendaraan"));
    Ok(inertia::render("vehicles/index", props! { vehicles, filters }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut vehicle: Vehicle,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    if vehicle.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }
    let code = vehicle.code.clone();
    update!(vehicle {
        deleted_at: laravel::now(),
        deleted_by: user.id as i64
    })
    .await?;
    inertia.flash("success", format!("Kendaraan {code} dihapus."));
    Ok(Redirect::back())
}
