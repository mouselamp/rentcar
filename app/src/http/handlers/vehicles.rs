use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Insurance, InsuranceType, Manufacture, Ownership, User, Variant, Vehicle, VehicleType};
use crate::support::listing::{ListQuery, SortDir};

#[laravel::input(fills = Vehicle)]
#[validate(authenticated)]
pub struct VehicleForm {
    #[validate(
        required.message("Plat wajib diisi."),
        max_length(20).message("Plat maksimal 20 karakter.")
    )]
    plate: String,
    #[validate(required.message("Kepemilikan wajib diisi."), invalid = "Kepemilikan tidak valid.")]
    ownership: Ownership,
    #[validate(
        required.message("Merek wajib diisi."),
        exists(Manufacture::id, filter = Manufacture::is_not_deleted()).message("Merek tidak ditemukan."),
        invalid = "Merek tidak valid."
    )]
    manufacture_id: i64,
    #[validate(
        required.message("Varian wajib diisi."),
        exists(Variant::id, filter = Variant::is_not_deleted()).message("Varian tidak ditemukan."),
        invalid = "Varian tidak valid."
    )]
    variant_id: i64,
    #[validate(
        exists(VehicleType::id, filter = VehicleType::is_not_deleted()).message("Tipe tidak ditemukan."),
        invalid = "Tipe tidak valid."
    )]
    vehicle_type_id: Option<i64>,
    #[validate(max_length(255).message("Warna maksimal 255 karakter."))]
    color: Option<String>,
    #[validate(max_length(255).message("No. rangka maksimal 255 karakter."))]
    chassis_number: Option<String>,
    #[validate(max_length(255).message("No. mesin maksimal 255 karakter."))]
    engine_number: Option<String>,
    #[validate(
        min_value(0).message("Kapasitas BBM tidak boleh negatif."),
        invalid = "Kapasitas BBM harus berupa angka."
    )]
    fuel_capacity: Option<i32>,
    #[validate(invalid = "Tgl produksi harus tanggal yang valid.")]
    manufacture_date: Option<Date>,
    #[validate(invalid = "Mulai operasi harus tanggal yang valid.")]
    operate_start: Option<Date>,
    #[validate(max_length(255).message("No. GPS maksimal 255 karakter."))]
    gps_number: Option<String>,

    #[serde(default)]
    is_active: bool,
    #[validate(
        required_if(is_active, false).message("Alasan non-aktif wajib diisi bila status non-aktif."),
        max_length(1000).message("Alasan non-aktif maksimal 1000 karakter.")
    )]
    inactive_reason: Option<String>,

    #[validate(
        required.message("No. STNK wajib diisi."),
        max_length(255).message("No. STNK maksimal 255 karakter.")
    )]
    registration_number: String,
    #[validate(
        required.message("Nama STNK wajib diisi."),
        max_length(255).message("Nama STNK maksimal 255 karakter.")
    )]
    registration_name: String,
    #[validate(
        required.message("STNK expired wajib diisi."),
        invalid = "STNK expired harus tanggal yang valid."
    )]
    registration_expired: Date,
    #[validate(max_length(1000).message("Alamat STNK maksimal 1000 karakter."))]
    registration_address: Option<String>,
    #[validate(max_length(255).message("No. BPKB maksimal 255 karakter."))]
    ownership_number: Option<String>,
    #[validate(invalid = "KIR expired harus tanggal yang valid.")]
    kir_expired: Option<Date>,

    #[serde(default)]
    insurance_status: bool,
    #[validate(
        required_if(insurance_status, true).message("Perusahaan asuransi wajib diisi bila asuransi aktif."),
        exists(Insurance::id, filter = Insurance::is_not_deleted()).message("Perusahaan asuransi tidak ditemukan."),
        invalid = "Perusahaan asuransi tidak valid."
    )]
    insurance_id: Option<i64>,
    #[validate(
        required_if(insurance_status, true).message("Jenis asuransi wajib diisi bila asuransi aktif."),
        exists(InsuranceType::id, filter = InsuranceType::is_not_deleted()).message("Jenis asuransi tidak ditemukan."),
        invalid = "Jenis asuransi tidak valid."
    )]
    insurance_type_id: Option<i64>,
    #[validate(
        required_if(insurance_status, true).message("No. polis wajib diisi bila asuransi aktif."),
        max_length(255).message("No. polis maksimal 255 karakter.")
    )]
    polis_number: Option<String>,
    #[validate(
        required_if(insurance_status, true).message("Mulai wajib diisi bila asuransi aktif."),
        invalid = "Mulai harus tanggal yang valid."
    )]
    start_date: Option<Date>,
    #[validate(
        required_if(insurance_status, true).message("Berakhir wajib diisi bila asuransi aktif."),
        after_or_equal(start_date).message("Tanggal berakhir tidak boleh sebelum tanggal mulai."),
        invalid = "Berakhir harus tanggal yang valid."
    )]
    end_date: Option<Date>,
    #[validate(
        required_if(insurance_status, true).message("Premi wajib diisi bila asuransi aktif."),
        min_value(0).message("Premi tidak boleh negatif."),
        max_value(9_999_999_999_999_i64).message("Premi maksimal 9.999.999.999.999."),
        invalid = "Premi harus berupa angka."
    )]
    premi: Option<Decimal>,

    #[validate(
        min_value(0).message("KM terakhir tidak boleh negatif."),
        invalid = "KM terakhir harus berupa angka."
    )]
    last_km: Option<i64>,
    #[validate(invalid = "Tanggal update KM harus tanggal yang valid.")]
    last_km_date: Option<Date>,
}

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
    ensure_active(&vehicle)?;
    let code = vehicle.code.clone();
    update!(vehicle {
        deleted_at: laravel::now(),
        deleted_by: user.id as i64
    })
    .await?;
    inertia.flash("success", format!("Kendaraan {code} dihapus."));
    Ok(Redirect::back())
}

#[derive(Serialize)]
struct Choice {
    value: i64,
    label: String,
}

#[derive(Serialize)]
struct VariantChoice {
    value: i64,
    label: String,
    manufacture_id: i64,
}

#[derive(Serialize)]
struct OwnershipChoice {
    value: Ownership,
    label: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FormOptions {
    ownership: Vec<OwnershipChoice>,
    manufactures: Vec<Choice>,
    variants: Vec<VariantChoice>,
    types: Vec<Choice>,
    insurances: Vec<Choice>,
    insurance_types: Vec<Choice>,
}

#[derive(Serialize)]
struct VehicleValues {
    id: i64,
    code: String,
    plate: String,
    ownership: Ownership,
    manufacture_id: i64,
    variant_id: i64,
    vehicle_type_id: Option<i64>,
    color: Option<String>,
    chassis_number: Option<String>,
    engine_number: Option<String>,
    fuel_capacity: Option<i32>,
    manufacture_date: Option<Date>,
    operate_start: Option<Date>,
    gps_number: Option<String>,
    is_active: bool,
    inactive_reason: Option<String>,
    registration_number: String,
    registration_name: String,
    registration_expired: Date,
    registration_address: Option<String>,
    ownership_number: Option<String>,
    kir_expired: Option<Date>,
    insurance_status: bool,
    insurance_id: Option<i64>,
    insurance_type_id: Option<i64>,
    polis_number: Option<String>,
    start_date: Option<Date>,
    end_date: Option<Date>,
    premi: Option<Decimal>,
    last_km: Option<i64>,
    last_km_date: Option<Date>,
}

impl From<Vehicle> for VehicleValues {
    fn from(vehicle: Vehicle) -> Self {
        Self {
            id: vehicle.id,
            code: vehicle.code,
            plate: vehicle.plate,
            ownership: vehicle.ownership,
            manufacture_id: vehicle.manufacture_id,
            variant_id: vehicle.variant_id,
            vehicle_type_id: vehicle.vehicle_type_id,
            color: vehicle.color,
            chassis_number: vehicle.chassis_number,
            engine_number: vehicle.engine_number,
            fuel_capacity: vehicle.fuel_capacity,
            manufacture_date: vehicle.manufacture_date,
            operate_start: vehicle.operate_start,
            gps_number: vehicle.gps_number,
            is_active: vehicle.is_active,
            inactive_reason: vehicle.inactive_reason,
            registration_number: vehicle.registration_number,
            registration_name: vehicle.registration_name,
            registration_expired: vehicle.registration_expired,
            registration_address: vehicle.registration_address,
            ownership_number: vehicle.ownership_number,
            kir_expired: vehicle.kir_expired,
            insurance_status: vehicle.insurance_status,
            insurance_id: vehicle.insurance_id,
            insurance_type_id: vehicle.insurance_type_id,
            polis_number: vehicle.polis_number,
            start_date: vehicle.start_date,
            end_date: vehicle.end_date,
            premi: vehicle.premi,
            last_km: vehicle.last_km,
            last_km_date: vehicle.last_km_date,
        }
    }
}

async fn form_options() -> laravel::Result<FormOptions> {
    let manufactures = Manufacture::query()
        .filter(Manufacture::is_not_deleted())
        .order_by(Manufacture::name.asc())
        .order_by(Manufacture::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| Choice {
            value: row.id,
            label: row.name,
        })
        .collect();
    let variants = Variant::query()
        .filter(Variant::is_not_deleted())
        .order_by(Variant::name.asc())
        .order_by(Variant::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| VariantChoice {
            value: row.id,
            label: row.name,
            manufacture_id: row.manufacture_id,
        })
        .collect();
    let types = VehicleType::query()
        .filter(VehicleType::is_not_deleted())
        .order_by(VehicleType::name.asc())
        .order_by(VehicleType::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| Choice {
            value: row.id,
            label: row.name,
        })
        .collect();
    let insurances = Insurance::query()
        .filter(Insurance::is_not_deleted())
        .order_by(Insurance::name.asc())
        .order_by(Insurance::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| Choice {
            value: row.id,
            label: row.name,
        })
        .collect();
    let insurance_types = InsuranceType::query()
        .filter(InsuranceType::is_not_deleted())
        .order_by(InsuranceType::name.asc())
        .order_by(InsuranceType::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| Choice {
            value: row.id,
            label: row.name,
        })
        .collect();
    let ownership = [Ownership::Private, Ownership::Investor, Ownership::Partnership]
        .into_iter()
        .map(|value| OwnershipChoice {
            value,
            label: value.label(),
        })
        .collect();

    Ok(FormOptions {
        ownership,
        manufactures,
        variants,
        types,
        insurances,
        insurance_types,
    })
}

impl VehicleForm {
    /// A vehicle without insurance carries no policy data, so stale dates never raise document warnings.
    fn clear_insurance_when_off(&mut self) {
        if !self.insurance_status {
            self.insurance_id = None;
            self.insurance_type_id = None;
            self.polis_number = None;
            self.start_date = None;
            self.end_date = None;
            self.premi = None;
        }
    }
}

/// The variant must exist under the brand the user picked; rules cannot compare two columns.
async fn ensure_variant_matches_brand(input: &VehicleForm) -> laravel::Result<()> {
    let matches = Variant::query()
        .filter(
            Variant::id.eq(input.variant_id)
                & Variant::manufacture_id.eq(input.manufacture_id)
                & Variant::is_not_deleted(),
        )
        .exists()
        .await?;
    if !matches {
        invalid!(variant_id => "Varian tidak sesuai dengan merek yang dipilih.");
    }
    Ok(())
}

fn ensure_active(vehicle: &Vehicle) -> laravel::Result<()> {
    if vehicle.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn create() -> laravel::Result<Page> {
    head::merge(Head::new().title("Tambah kendaraan"));
    Ok(inertia::render(
        "vehicles/form",
        props! { vehicle => Option::<VehicleValues>::None, options => form_options().await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(mut input): Valid<VehicleForm>,
) -> laravel::Result<Redirect> {
    input.clear_insurance_when_off();
    ensure_variant_matches_brand(&input).await?;
    let vehicle = create!(Vehicle {
        code: Vehicle::next_code().await?,
        created_by: user.id as i64,
        ..input
    })
    .await?;
    inertia.flash("success", format!("Kendaraan {} disimpan.", vehicle.code));
    Ok(Redirect::to("/vehicles"))
}

pub async fn edit(vehicle: Vehicle) -> laravel::Result<Page> {
    ensure_active(&vehicle)?;
    head::merge(Head::new().title("Ubah kendaraan"));
    Ok(inertia::render(
        "vehicles/form",
        props! { vehicle => VehicleValues::from(vehicle), options => form_options().await? },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut vehicle: Vehicle,
    inertia: Inertia,
    Valid(mut input): Valid<VehicleForm>,
) -> laravel::Result<Redirect> {
    ensure_active(&vehicle)?;
    input.clear_insurance_when_off();
    ensure_variant_matches_brand(&input).await?;
    update!(vehicle {
        updated_by: user.id as i64,
        ..input
    })
    .await?;
    inertia.flash("success", format!("Kendaraan {} diperbarui.", vehicle.code));
    Ok(Redirect::to("/vehicles"))
}
