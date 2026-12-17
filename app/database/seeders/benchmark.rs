use laravel::db::{self, seeder};
use laravel::model::{create, row};
use laravel::time::{Span, civil::Date};

use crate::models::{
    Bank, Booking, Insurance, InsuranceType, Manufacture, Ownership, User, Variant, Vehicle, VehicleType,
};

pub const BENCH_REFERENCE_DATE: &str = "2026-12-01";
const CHUNK: usize = 1_000;

pub struct Volumes {
    pub banks: usize,
    pub manufactures: usize,
    pub variants: usize,
    pub types: usize,
    pub insurances: usize,
    pub insurance_types: usize,
    pub vehicles: usize,
    pub bookings: usize,
}

pub const BENCH: Volumes = Volumes {
    banks: 500,
    manufactures: 50,
    variants: 300,
    types: 10,
    insurances: 20,
    insurance_types: 5,
    vehicles: 10_000,
    bookings: 200_000,
};

#[derive(Debug, PartialEq)]
pub struct BenchPlan {
    pub banks: Vec<BankSeed>,
    pub manufactures: Vec<NamedSeed>,
    pub variants: Vec<VariantSeed>,
    pub types: Vec<NamedSeed>,
    pub insurances: Vec<NamedSeed>,
    pub insurance_types: Vec<NamedSeed>,
    pub vehicles: Vec<VehicleSeed>,
    pub bookings: Vec<BookingSeed>,
}

#[derive(Debug, PartialEq)]
pub struct NamedSeed {
    pub code: String,
    pub name: String,
}

pub type BankSeed = NamedSeed;

#[derive(Debug, PartialEq)]
pub struct VariantSeed {
    pub code: String,
    pub name: String,
    pub manufacture: usize,
}

#[derive(Debug, PartialEq)]
pub struct VehicleSeed {
    pub code: String,
    pub plate: String,
    pub variant: usize,
    pub vehicle_type: usize,
    pub is_active: bool,
    pub deleted: bool,
    pub registration_expired: Date,
    pub kir_expired: Option<Date>,
    pub end_date: Option<Date>,
    pub insurer: Option<usize>,
    pub insurance_type: Option<usize>,
}

#[derive(Debug, PartialEq)]
pub struct BookingSeed {
    pub code: String,
    pub vehicle: usize,
    pub booking_at: Date,
    pub deleted: bool,
}

struct Lcg(u64);

impl Lcg {
    fn index(&mut self, size: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((self.0 as u128 * size as u128) >> 64) as usize
    }

    // Shuffle each attribute separately so exact quotas don't correlate with one another.
    fn flags(&mut self, size: usize, percent: usize) -> Vec<bool> {
        let mut values: Vec<_> = (0..size).map(|i| i < size * percent / 100).collect();
        for i in (1..size).rev() {
            values.swap(i, self.index(i + 1));
        }
        values
    }

    fn date(&mut self, reference: Date, min: i64, max: i64) -> Date {
        let offset = min + self.index((max - min + 1) as usize) as i64;
        reference
            .checked_add(Span::new().days(offset))
            .expect("benchmark date in range")
    }
}

fn catalog(size: usize, prefix: &str, name: &str) -> Vec<NamedSeed> {
    (1..=size)
        .map(|i| NamedSeed {
            code: format!("{prefix}{i:03}"),
            name: format!("{name} {i:03}"),
        })
        .collect()
}

pub fn plan(v: &Volumes, reference: Date) -> BenchPlan {
    let mut rng = Lcg(20261201);
    let mut banks = catalog(v.banks, "BNK", "Bank Arunika");
    for (i, bank) in banks.iter_mut().enumerate() {
        bank.code = format!("BNK{:06}", i + 1);
        if i % 10 == 0 {
            bank.name = format!("Bank Sejahtera {:03}", i + 1);
        }
    }
    let variants = (0..v.variants)
        .map(|i| VariantSeed {
            code: format!("VAR{:03}", i + 1),
            name: format!("Lintas {:03}", i + 1),
            manufacture: i % v.manufactures,
        })
        .collect();
    let active = rng.flags(v.vehicles, 90);
    let deleted = rng.flags(v.vehicles, 1);
    let kir = rng.flags(v.vehicles, 80);
    let insured = rng.flags(v.vehicles, 85);
    let vehicles = (0..v.vehicles)
        .map(|i| VehicleSeed {
            code: format!("VHC{:06}", i + 1),
            plate: format!("B {} ZQ{}", 1000 + i % 9000, if i < 9000 { "R" } else { "S" }),
            variant: rng.index(v.variants),
            vehicle_type: rng.index(v.types),
            is_active: active[i],
            deleted: deleted[i],
            registration_expired: rng.date(reference, -60, 365),
            kir_expired: kir[i].then(|| rng.date(reference, -60, 365)),
            end_date: insured[i].then(|| rng.date(reference, -30, 400)),
            insurer: insured[i].then(|| rng.index(v.insurances)),
            insurance_type: insured[i].then(|| rng.index(v.insurance_types)),
        })
        .collect();
    let available = deleted.iter().filter(|&&removed| !removed).count();
    let cancelled = rng.flags(v.bookings, 1);
    let bookings = (0..v.bookings)
        .map(|i| BookingSeed {
            code: format!("BKG{:07}", i + 1),
            vehicle: rng.index(available),
            booking_at: rng.date(reference, -365, -1),
            deleted: cancelled[i],
        })
        .collect();
    BenchPlan {
        banks,
        manufactures: catalog(v.manufactures, "MFR", "Nusa Motor"),
        variants,
        types: catalog(v.types, "VTP", "Tipe Armada"),
        insurances: catalog(v.insurances, "INS", "Lindung Nusa"),
        insurance_types: catalog(v.insurance_types, "ITP", "Perlindungan"),
        vehicles,
        bookings,
    }
}

#[seeder(without_events)]
pub async fn benchmark() -> laravel::Result<()> {
    populate(&BENCH, BENCH_REFERENCE_DATE.parse()?, false).await
}

/// Integration tests use a smaller fixture on a numbered test copy.
pub async fn fill(volumes: &Volumes, reference: Date) -> laravel::Result<()> {
    populate(volumes, reference, true).await
}

async fn populate(volumes: &Volumes, reference: Date, allow_test_copy: bool) -> laravel::Result<()> {
    db::transaction(async |_| {
        let target = db::query!("SELECT current_database()::text")
            .use_write_connection()
            .scalar::<String>()
            .await?
            .unwrap_or_default();
        let test_copy = target
            .strip_prefix("rentcar_test_")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|byte| byte.is_ascii_digit()));
        if !(target == "rentcar_bench" || allow_test_copy && test_copy) {
            return Err(laravel::Error::msg("benchmark seeding requires rentcar_bench"));
        }
        let occupied = db::query!(
            "SELECT EXISTS (SELECT 1 FROM core_user)
            OR EXISTS (SELECT 1 FROM banks) OR EXISTS (SELECT 1 FROM manufactures)
            OR EXISTS (SELECT 1 FROM variants) OR EXISTS (SELECT 1 FROM vehicle_types)
            OR EXISTS (SELECT 1 FROM insurances) OR EXISTS (SELECT 1 FROM insurance_types)
            OR EXISTS (SELECT 1 FROM vehicles) OR EXISTS (SELECT 1 FROM bookings)"
        )
        .use_write_connection()
        .scalar::<bool>()
        .await?;
        if occupied != Some(false) {
            return Err(laravel::Error::msg(
                "benchmark seeding requires empty application tables",
            ));
        }
        let data = plan(volumes, reference);
        let admin = create!(User {
            username: "admin",
            email: "admin@example.test",
            password: "password",
            is_active: true
        })
        .await?;
        let author = i64::try_from(admin.id).map_err(|_| laravel::Error::msg("invalid audit id"))?;
        for chunk in data.banks.chunks(CHUNK) {
            Bank::insert(chunk.iter().map(|b| {
                row!(Bank {
                    code: b.code.clone(),
                    name: b.name.clone(),
                    branch_name: "Kantor Pusat",
                    created_by: author,
                })
            }))
            .await?;
        }
        insert_fleet(&data, author).await?;
        let banks = volumes.banks as i64;
        let vehicles = volumes.vehicles as i64;
        db::query!("SELECT setval('bank_code_seq', {banks}), setval('vehicle_code_seq', {vehicles})")
            .use_write_connection()
            .statement()
            .await?;
        Ok(())
    })
    .await
}

async fn insert_fleet(data: &BenchPlan, author: i64) -> laravel::Result<()> {
    // Resolve actual generated keys by code. Sequences can advance even on a rolled-back run.
    macro_rules! insert_catalog {
        ($model:ident, $rows:expr) => {{
            for chunk in $rows.chunks(CHUNK) {
                $model::insert(chunk.iter().map(|item| {
                    row!($model {
                        code: item.code.clone(),
                        name: item.name.clone(),
                        created_by: author,
                    })
                }))
                .await?;
            }
            $model::query()
                .filter($model::is_not_deleted())
                .order_by($model::code)
                .pluck($model::id)
                .await?
        }};
    }
    let manufacturers = insert_catalog!(Manufacture, data.manufactures);
    let types = insert_catalog!(VehicleType, data.types);
    let insurers = insert_catalog!(Insurance, data.insurances);
    let insurance_types = insert_catalog!(InsuranceType, data.insurance_types);
    for chunk in data.variants.chunks(CHUNK) {
        Variant::insert(chunk.iter().map(|variant| {
            row!(Variant {
                code: variant.code.clone(),
                name: variant.name.clone(),
                manufacture_id: manufacturers[variant.manufacture],
                created_by: author,
            })
        }))
        .await?;
    }
    let variants = Variant::query()
        .filter(Variant::is_not_deleted())
        .order_by(Variant::code)
        .pluck(Variant::id)
        .await?;
    for chunk in data.vehicles.chunks(CHUNK) {
        Vehicle::insert(chunk.iter().map(|v| {
            row!(Vehicle {
                code: v.code.clone(),
                plate: v.plate.clone(),
                ownership: Ownership::Private,
                manufacture_id: manufacturers[data.variants[v.variant].manufacture],
                variant_id: variants[v.variant],
                vehicle_type_id: types[v.vehicle_type],
                is_active: v.is_active,
                inactive_reason: (!v.is_active).then_some("Perawatan berkala"),
                registration_number: format!("REG-{}", v.code),
                registration_name: "Armada Nusa Fiktif",
                registration_expired: v.registration_expired,
                kir_expired: v.kir_expired,
                insurance_status: v.end_date.is_some(),
                insurance_id: v.insurer.map(|i| insurers[i]),
                insurance_type_id: v.insurance_type.map(|i| insurance_types[i]),
                polis_number: v.end_date.map(|_| format!("POL-{}", v.code)),
                start_date: v
                    .end_date
                    .map(|end| end.checked_sub(Span::new().years(1)).expect("valid policy start")),
                end_date: v.end_date,
                created_by: author,
                deleted_at: v.deleted.then(laravel::now),
                deleted_by: v.deleted.then_some(author),
            })
        }))
        .await?;
    }
    let vehicles = Vehicle::query()
        .filter(Vehicle::is_not_deleted())
        .order_by(Vehicle::code)
        .pluck(Vehicle::id)
        .await?;
    for chunk in data.bookings.chunks(CHUNK) {
        Booking::insert(chunk.iter().map(|booking| {
            row!(Booking {
                code: booking.code.clone(),
                vehicle_id: vehicles[booking.vehicle],
                booking_at: booking.booking_at,
                deleted_at: booking.deleted.then(laravel::now),
            })
        }))
        .await?;
    }
    Ok(())
}
