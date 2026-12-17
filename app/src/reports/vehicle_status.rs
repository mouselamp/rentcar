use laravel::db::{self, col};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::{Span, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{Manufacture, VehicleType};

pub const PER_PAGE: u64 = 25;
const WARNING_DAYS: [u32; 3] = [30, 60, 90];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum StatusFilter {
    Active,
    Inactive,
}

/// Report filters from the URL. A broken value falls back to "no filter" instead of failing the page.
#[laravel::query]
#[derive(Clone, Serialize)]
pub struct VehicleStatusFilters {
    pub status: Option<StatusFilter>,
    pub vehicle_type_id: Option<i64>,
    pub manufacture_id: Option<i64>,
    /// Only 30, 60 or 90.
    pub warning_days: Option<u32>,
    pub period_start: Option<Date>,
    pub period_end: Option<Date>,
}

impl VehicleStatusFilters {
    pub fn normalized(mut self) -> Self {
        self.warning_days = self.warning_days.filter(|days| WARNING_DAYS.contains(days));
        self
    }

    /// The booking period only applies when both ends are present.
    fn period(&self) -> Option<(Date, Date)> {
        Some((self.period_start?, self.period_end?))
    }
}

#[derive(db::FromRow, Serialize)]
pub struct VehicleStatusRow {
    pub id: i64,
    pub plate: String,
    pub vehicle_type: Option<String>,
    pub brand: String,
    pub variant: String,
    pub is_active: bool,
    pub inactive_reason: Option<String>,
    pub registration_number: String,
    pub registration_expired: Date,
    pub kir_expired: Option<Date>,
    pub polis_number: Option<String>,
    pub insurer: Option<String>,
    pub end_date: Option<Date>,
    pub last_km: Option<i64>,
    pub last_km_date: Option<Date>,
    pub booking_count: i64,
}

/// `today` is the Jakarta business date, so "due within N days" never follows the UTC date.
pub fn query(filters: &VehicleStatusFilters, today: Date) -> db::Builder {
    let mut bookings = db::table("bookings as b")
        .select([col("*").count()])
        .filter(col("b.vehicle_id").eq(col("v.id")) & col("b.deleted_at").is_null());
    if let Some((start, end)) = filters.period() {
        bookings = bookings.filter(col("b.booking_at").between(start, end));
    }

    let limit = filters
        .warning_days
        .and_then(|days| today.checked_add(Span::new().days(i64::from(days))).ok());

    db::table("vehicles as v")
        .join("manufactures as m", col("m.id").eq(col("v.manufacture_id")))
        .join("variants as va", col("va.id").eq(col("v.variant_id")))
        .left_join("vehicle_types as t", col("t.id").eq(col("v.vehicle_type_id")))
        .left_join("insurances as i", col("i.id").eq(col("v.insurance_id")))
        .select([
            "v.id",
            "v.plate",
            "t.name as vehicle_type",
            "m.name as brand",
            "va.name as variant",
            "v.is_active",
            "v.inactive_reason",
            "v.registration_number",
            "v.registration_expired",
            "v.kir_expired",
            "v.polis_number",
            "i.name as insurer",
            "v.end_date",
            "v.last_km",
            "v.last_km_date",
        ])
        .add_select([bookings.alias("booking_count")])
        .filter(col("v.deleted_at").is_null())
        .filter(
            filters
                .status
                .map(|status| col("v.is_active").eq(status == StatusFilter::Active)),
        )
        .filter(filters.vehicle_type_id.map(|id| col("v.vehicle_type_id").eq(id)))
        .filter(filters.manufacture_id.map(|id| col("v.manufacture_id").eq(id)))
        .filter(limit.map(|limit| {
            col("v.registration_expired").le(limit) | col("v.kir_expired").le(limit) | col("v.end_date").le(limit)
        }))
        .order_by(col("v.plate").asc())
        .order_by(col("v.id").asc())
}

pub async fn page(filters: &VehicleStatusFilters, today: Date) -> laravel::Result<Paginator<VehicleStatusRow>> {
    Ok(query(filters, today)
        .paginate::<VehicleStatusRow>(PER_PAGE)
        .await?
        .appends(filters))
}

pub async fn all(filters: &VehicleStatusFilters, today: Date) -> laravel::Result<Vec<VehicleStatusRow>> {
    query(filters, today).get::<VehicleStatusRow>().await
}

pub async fn options() -> laravel::Result<serde_json::Value> {
    let types: Vec<_> = VehicleType::query()
        .filter(VehicleType::is_not_deleted())
        .order_by(VehicleType::name.asc())
        .order_by(VehicleType::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| json!({ "value": row.id, "label": row.name }))
        .collect();
    let manufactures: Vec<_> = Manufacture::query()
        .filter(Manufacture::is_not_deleted())
        .order_by(Manufacture::name.asc())
        .order_by(Manufacture::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| json!({ "value": row.id, "label": row.name }))
        .collect();
    Ok(json!({ "types": types, "manufactures": manufactures }))
}
