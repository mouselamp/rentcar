use laravel::db::{self, seeder};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::Span;

use crate::models::{
    Bank, Booking, Insurance, InsuranceType, Manufacture, Ownership, User, Variant, Vehicle, VehicleType,
};
use crate::support::calendar;

pub mod benchmark;
pub use benchmark::benchmark;

const MANUFACTURERS: [&str; 6] = [
    "Arunika",
    "Cakra",
    "Kencana Auto",
    "Samudra Motor",
    "Bentala",
    "Nusa Kendara",
];
const VARIANTS: [&str; 3] = ["Raya", "Laras", "Lintas"];
const VEHICLE_TYPES: [&str; 5] = ["MPV", "SUV", "Sedan", "Minibus", "Pikap"];
const INSURERS: [&str; 4] = ["Teduh Raya", "Lindung Prima", "Payung Sentosa", "Aman Sejahtera"];
const INSURANCE_TYPES: [&str; 3] = ["All Risk", "TLO", "Kombinasi"];
const BANKS: [&str; 12] = [
    "Bank Nirmala",
    "Bank Purnacaya",
    "Bank Cendana Wangi",
    "Bank Embun Senja",
    "Bank Bukit Laras",
    "Bank Lentera Pagi",
    "Bank Pesisir Teduh",
    "Bank Awan Nusa",
    "Bank Serambi Bening",
    "Bank Taman Aruna",
    "Bank Rimba Cakrawala",
    "Bank Pelita Rona",
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    db::transaction(async |_| {
        let admin = create!(User::factory() { username: "admin", email: "admin@example.test" }).await?;
        create!(User::factory().inactive() { username: "nonaktif", email: "nonaktif@example.test" }).await?;
        let author =
            i64::try_from(admin.id).map_err(|_| laravel::Error::msg("demo user id does not fit audit column"))?;
        let today = calendar::today()?;

        for (index, name) in BANKS.into_iter().enumerate() {
            let deleted = index == 1;
            create!(Bank {
                code: Bank::next_code().await?,
                name,
                branch_name: if index % 2 == 0 { "Kantor Pusat" } else { "Cabang Utara" },
                created_by: author,
                deleted_at: deleted.then(laravel::now),
                deleted_by: deleted.then_some(author),
            })
            .await?;
        }

        let mut variants = Vec::new();
        for (index, name) in MANUFACTURERS.into_iter().enumerate() {
            let manufacture = create!(Manufacture {
                code: format!("MFR{:03}", index + 1),
                name,
                created_by: author,
            })
            .await?;
            for (offset, name) in VARIANTS.into_iter().enumerate() {
                variants.push(
                    create!(Variant {
                        code: format!("VAR{:03}", index * VARIANTS.len() + offset + 1),
                        name,
                        manufacture_id: manufacture.id,
                        created_by: author,
                    })
                    .await?,
                );
            }
        }

        let mut vehicle_types = Vec::new();
        for (index, name) in VEHICLE_TYPES.into_iter().enumerate() {
            vehicle_types.push(
                create!(VehicleType {
                    code: format!("VTP{:03}", index + 1),
                    name,
                    created_by: author,
                })
                .await?,
            );
        }
        let mut insurers = Vec::new();
        for (index, name) in INSURERS.into_iter().enumerate() {
            insurers.push(
                create!(Insurance {
                    code: format!("INS{:03}", index + 1),
                    name,
                    created_by: author,
                })
                .await?,
            );
        }
        let mut insurance_types = Vec::new();
        for (index, name) in INSURANCE_TYPES.into_iter().enumerate() {
            insurance_types.push(
                create!(InsuranceType {
                    code: format!("ITP{:03}", index + 1),
                    name,
                    created_by: author,
                })
                .await?,
            );
        }

        let mut vehicle_ids = Vec::new();
        for index in 0..30 {
            let variant = &variants[index % variants.len()];
            let number = index + 1;
            let inactive = index % 8 == 0;
            let registration_expired = today.checked_add(Span::new().days((index as i64 - 6) * 5))?;
            let insured = index % 6 != 0;
            let vehicle = create!(Vehicle {
                code: Vehicle::next_code().await?,
                plate: format!("B {} ZQR", 1_200 + number),
                ownership: [Ownership::Private, Ownership::Investor, Ownership::Partnership][index % 3],
                manufacture_id: variant.manufacture_id,
                variant_id: variant.id,
                vehicle_type_id: vehicle_types[index % vehicle_types.len()].id,
                color: ["Putih", "Abu-abu", "Hitam"][index % 3],
                manufacture_date: today.checked_sub(Span::new().years(5).months(index as i64 % 12))?,
                operate_start: today.checked_sub(Span::new().years(4))?,
                fuel_capacity: 45 + (index as i32 % 4) * 5,
                is_active: !inactive,
                inactive_reason: inactive.then_some("Perawatan berkala"),
                registration_number: format!("REG-{number:05}"),
                registration_name: "PT Roda Sembada Fiktif",
                registration_expired,
                registration_address: "Jalan Contoh 12",
                kir_expired: registration_expired.checked_add(Span::new().months(2))?,
                last_km: 12_500 + index as i64 * 1_250,
                last_km_date: today,
                insurance_id: insured.then(|| insurers[index % insurers.len()].id),
                polis_number: insured.then(|| format!("POL-{number:05}")),
                start_date: insured.then(|| today.checked_sub(Span::new().months(8))).transpose()?,
                end_date: insured.then(|| today.checked_add(Span::new().months(4))).transpose()?,
                insurance_type_id: insured.then(|| insurance_types[index % insurance_types.len()].id),
                premi: insured.then(|| Decimal::from(1_200_000 + index as i64 * 25_000)),
                insurance_status: insured,
                created_by: author,
            })
            .await?;
            vehicle_ids.push(vehicle.id);
        }

        let start = today.checked_sub(Span::new().months(12))?;
        let days = i64::from(start.until(today)?.get_days());
        for index in 0..400 {
            let number = index + 1;
            create!(Booking {
                code: format!("BKG{number:07}"),
                vehicle_id: vehicle_ids[index % vehicle_ids.len()],
                booking_at: start.checked_add(Span::new().days((index as i64 * 19) % (days + 1)))?,
                deleted_at: (index % 23 == 0).then(laravel::now),
            })
            .await?;
        }

        Ok(())
    })
    .await
}
