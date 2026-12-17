use std::path::Path;

use laravel::db::{self, col};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::{Dates, Span, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use spatie_simple_excel::chrono::NaiveDate;
use spatie_simple_excel::{Format, Row, SimpleExcelWriter, Value};

use crate::models::{Manufacture, VehicleType};

pub const PER_PAGE: u64 = 25;
pub const PDF_ROW_LIMIT: usize = 1_000;
pub const EXPORT_HEADERS: [&str; 16] = [
    "No",
    "Plat",
    "Tipe",
    "Merek",
    "Varian",
    "Status",
    "Alasan non-aktif",
    "No. STNK",
    "STNK expired",
    "KIR expired",
    "No. polis",
    "Asuransi",
    "Polis expired",
    "KM terakhir",
    "Tgl update KM",
    "Pemakaian",
];
const FONT: &[u8] = include_bytes!("../../resources/fonts/InterVariable.woff2");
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

pub async fn options() -> laravel::Result<Json> {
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

fn status_label(active: bool) -> &'static str {
    if active { "Aktif" } else { "Non-Aktif" }
}

fn spreadsheet_date(date: Date) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(
        i32::from(date.year()),
        u32::from(date.month().unsigned_abs()),
        u32::from(date.day().unsigned_abs()),
    )
}

fn text(value: &Option<String>) -> Value {
    Value::String(value.clone().unwrap_or_default())
}

fn date_value(date: Option<Date>) -> Value {
    date.and_then(spreadsheet_date)
        .and_then(|naive| naive.and_hms_opt(0, 0, 0))
        .map_or_else(|| Value::String(String::new()), Value::DateTime)
}

fn excel_error(error: spatie_simple_excel::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

/// Writes every row to `path`. Identifiers stay text, counts and kilometres stay numbers, and dates are date cells.
pub fn write_xlsx(rows: &[VehicleStatusRow], path: &Path) -> laravel::Result<()> {
    let mut writer = SimpleExcelWriter::create(path).map_err(excel_error)?;
    writer.add_header(EXPORT_HEADERS).map_err(excel_error)?;
    let date_format = Format::new().set_num_format("dd/mm/yyyy");
    let kilometres = Format::new().set_num_format("#,##0");
    for (index, row) in rows.iter().enumerate() {
        let mut cells = Row::new(vec![
            Value::Int(i64::try_from(index + 1).unwrap_or(i64::MAX)),
            Value::String(row.plate.clone()),
            text(&row.vehicle_type),
            Value::String(row.brand.clone()),
            Value::String(row.variant.clone()),
            Value::String(status_label(row.is_active).to_owned()),
            text(&row.inactive_reason),
            Value::String(row.registration_number.clone()),
            date_value(Some(row.registration_expired)),
            date_value(row.kir_expired),
            text(&row.polis_number),
            text(&row.insurer),
            date_value(row.end_date),
            row.last_km.map_or_else(|| Value::String(String::new()), Value::Int),
            date_value(row.last_km_date),
            Value::Int(row.booking_count),
        ]);
        for column in [8, 9, 12, 14] {
            if matches!(cells[column], Value::DateTime(_)) {
                cells
                    .set_cell_format(column, date_format.clone())
                    .map_err(excel_error)?;
            }
        }
        if matches!(cells[13], Value::Int(_)) {
            cells.set_cell_format(13, kilometres.clone()).map_err(excel_error)?;
        }
        writer.add_row(cells).map_err(excel_error)?;
    }
    writer.close().map_err(excel_error)?;
    Ok(())
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (position, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if position <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn short(date: Date) -> String {
    date.format("%d/%m/%Y")
}

fn dash(value: Option<&str>) -> String {
    value.filter(|text| !text.is_empty()).unwrap_or("—").to_owned()
}

fn thousands(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if value < 0 { format!("-{out}") } else { out }
}

fn option_label(options: &Json, group: &str, id: Option<i64>) -> Option<String> {
    let id = id?;
    options[group]
        .as_array()?
        .iter()
        .find(|option| option["value"].as_i64() == Some(id))
        .and_then(|option| option["label"].as_str().map(str::to_owned))
}

/// The filters in words, as shown above the table (UI summary and PDF header share this wording).
pub fn filter_summary(filters: &VehicleStatusFilters, options: &Json) -> String {
    let mut parts = vec![
        match filters.status {
            Some(StatusFilter::Active) => "Aktif".to_owned(),
            Some(StatusFilter::Inactive) => "Non-Aktif".to_owned(),
            None => "semua status".to_owned(),
        },
        option_label(options, "types", filters.vehicle_type_id).unwrap_or_else(|| "semua tipe".to_owned()),
        option_label(options, "manufactures", filters.manufacture_id).unwrap_or_else(|| "semua merek".to_owned()),
    ];
    if let Some(days) = filters.warning_days {
        parts.push(format!("peringatan {days} hari"));
    }
    if let Some((start, end)) = filters.period() {
        parts.push(format!("periode booking {}–{}", short(start), short(end)));
    }
    parts.join(" · ")
}

/// View data for `pdfs.vehicle-status`. Dates and numbers arrive already formatted; `*_past` marks dates before `today`.
pub fn pdf_data(
    rows: &[VehicleStatusRow],
    filters: &VehicleStatusFilters,
    today: Date,
    printed_at: &str,
    printed_by: &str,
    options: &Json,
) -> Json {
    let rows: Vec<Json> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            json!({
                "no": index + 1,
                "plate": row.plate,
                "vehicle_type": dash(row.vehicle_type.as_deref()),
                "brand": row.brand,
                "variant": row.variant,
                "status": status_label(row.is_active),
                "inactive_reason": dash(row.inactive_reason.as_deref()),
                "registration_number": row.registration_number,
                "registration_expired": short(row.registration_expired),
                "registration_expired_past": row.registration_expired < today,
                "kir_expired": row.kir_expired.map_or_else(|| "—".to_owned(), short),
                "kir_expired_past": row.kir_expired.is_some_and(|date| date < today),
                "polis_number": dash(row.polis_number.as_deref()),
                "insurer": dash(row.insurer.as_deref()),
                "end_date": row.end_date.map_or_else(|| "—".to_owned(), short),
                "end_date_past": row.end_date.is_some_and(|date| date < today),
                "last_km": row.last_km.map_or_else(|| "—".to_owned(), thousands),
                "last_km_date": row.last_km_date.map_or_else(|| "—".to_owned(), short),
                "booking_count": thousands(row.booking_count),
            })
        })
        .collect();
    json!({
        "printed_at": printed_at,
        "printed_by": printed_by,
        "summary": filter_summary(filters, options),
        "total": thousands(i64::try_from(rows.len()).unwrap_or(i64::MAX)),
        "today": short(today),
        "font_base64": base64(FONT),
        "rows": rows,
    })
}
