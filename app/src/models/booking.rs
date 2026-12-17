use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

use super::Vehicle;

#[model]
pub struct Booking {
    pub id: i64,
    pub code: String,
    pub vehicle_id: i64,
    pub booking_at: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

impl Booking {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(Booking)]
pub struct BookingFactory;

impl BookingFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Booking> {
        let number = fake.unique().number(1..=99_999);
        create!(Booking {
            code: format!("TBKG{number:05}"),
            vehicle: Vehicle::factory(),
            booking_at: laravel::now().date(),
        })
    }
}
