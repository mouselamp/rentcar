use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model(table = "manufactures")]
pub struct Manufacture {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
}

impl Manufacture {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(Manufacture)]
pub struct ManufactureFactory;

impl ManufactureFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Manufacture> {
        let number = fake.unique().number(1..=99_999);
        create!(Manufacture {
            code: format!("TMFR{number:05}"),
            name: fake.word(),
        })
    }
}

#[model(table = "variants")]
pub struct Variant {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub manufacture_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,

    #[belongs_to]
    pub manufacture: BelongsTo<Manufacture>,
}

impl Variant {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(Variant)]
pub struct VariantFactory;

impl VariantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Variant> {
        let number = fake.unique().number(1..=99_999);
        create!(Variant {
            code: format!("TVAR{number:05}"),
            name: fake.word(),
            manufacture: Manufacture::factory(),
        })
    }
}

#[model(table = "vehicle_types")]
pub struct VehicleType {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
}

impl VehicleType {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(VehicleType)]
pub struct VehicleTypeFactory;

impl VehicleTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VehicleType> {
        let number = fake.unique().number(1..=99_999);
        create!(VehicleType {
            code: format!("TVTP{number:05}"),
            name: fake.word(),
        })
    }
}

#[model(table = "insurances")]
pub struct Insurance {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
}

impl Insurance {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(Insurance)]
pub struct InsuranceFactory;

impl InsuranceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Insurance> {
        let number = fake.unique().number(1..=99_999);
        create!(Insurance {
            code: format!("TINS{number:05}"),
            name: fake.word(),
        })
    }
}

#[model(table = "insurance_types")]
pub struct InsuranceType {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
}

impl InsuranceType {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(InsuranceType)]
pub struct InsuranceTypeFactory;

impl InsuranceTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<InsuranceType> {
        let number = fake.unique().number(1..=99_999);
        create!(InsuranceType {
            code: format!("TITP{number:05}"),
            name: fake.word(),
        })
    }
}
