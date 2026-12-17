use laravel::db::Condition;
use laravel::model::{BelongsTo, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use super::{Manufacture, Variant};
use crate::support::codes;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Ownership {
    Private,
    Investor,
    Partnership,
}

impl Ownership {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Private => "Pribadi",
            Self::Investor => "Investor",
            Self::Partnership => "Kemitraan",
        }
    }
}

#[model(hooks)]
pub struct Vehicle {
    pub id: i64,
    pub code: String,
    pub plate: String,
    pub ownership: Ownership,
    pub manufacture_id: i64,
    pub variant_id: i64,
    pub vehicle_type_id: Option<i64>,
    pub fuel_capacity: Option<i32>,
    pub chassis_number: Option<String>,
    pub engine_number: Option<String>,
    pub color: Option<String>,
    pub manufacture_date: Option<Date>,
    pub operate_start: Option<Date>,
    #[default]
    pub is_active: bool,
    pub inactive_reason: Option<String>,
    pub registration_number: String,
    pub registration_name: String,
    pub registration_expired: Date,
    pub registration_address: Option<String>,
    pub ownership_number: Option<String>,
    pub kir_expired: Option<Date>,
    pub last_km: Option<i64>,
    pub last_km_date: Option<Date>,
    pub gps_number: Option<String>,
    pub insurance_id: Option<i64>,
    pub polis_number: Option<String>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub insurance_type_id: Option<i64>,
    pub premi: Option<Decimal>,
    #[default]
    pub insurance_status: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,

    #[belongs_to]
    pub manufacture: BelongsTo<Manufacture>,
    #[belongs_to]
    pub variant: BelongsTo<Variant>,
}

impl Vehicle {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }

    pub async fn next_code() -> laravel::Result<String> {
        codes::next("VHC", "vehicle_code_seq").await
    }
}

impl Hooks for Vehicle {
    async fn creating(vehicle: &mut Draft<Self>) -> laravel::Result<()> {
        if vehicle.get(Self::manufacture_id).is_none()
            && let Some(variant_id) = vehicle.get(Self::variant_id)
        {
            let variant = Variant::query()
                .filter(Variant::id.eq(variant_id) & Variant::is_not_deleted())
                .first_or_fail()
                .await?;
            vehicle.set(Self::manufacture_id, variant.manufacture_id);
        }
        Ok(())
    }
}

#[factory(Vehicle)]
pub struct VehicleFactory;

impl VehicleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Vehicle> {
        let number = fake.unique().number(1..=99_999);
        create!(Vehicle {
            code: format!("TVHC{number:05}"),
            plate: format!("B {:04} ZQ", number % 10_000),
            ownership: Ownership::Private,
            variant: Variant::factory(),
            registration_number: format!("REG-{number:05}"),
            registration_name: fake.name(),
            registration_expired: laravel::now().date(),
            ..
        })
    }
}
