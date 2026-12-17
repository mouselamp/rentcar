use std::collections::HashMap;

use laravel::db;
use laravel::time::{Dates, Span, civil::Date};
use serde::Serialize;

const MONTHS_BACK: i64 = 11;
const SCHEDULE_MONTHS: i64 = 6;
const BRAND_SLICES: usize = 6;
const NEAREST: i64 = 5;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub today: String,
    pub kpi: Kpi,
    pub bookings_by_month: Vec<MonthCount>,
    pub composition: Composition,
    pub expiry_schedule: ExpirySchedule,
    pub nearest_expiring: Vec<NearestDocument>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kpi {
    pub vehicles: ActiveTotal,
    pub inactive: i64,
    pub documents: Documents,
    pub bookings: Bookings,
    pub idle30: i64,
}

#[derive(Serialize)]
pub struct ActiveTotal {
    pub active: i64,
    pub total: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Documents {
    pub due_soon: i64,
    pub overdue: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookings {
    pub last30: i64,
    pub previous30: i64,
}

#[derive(Serialize)]
pub struct MonthCount {
    pub month: String,
    pub count: i64,
}

#[derive(Serialize)]
pub struct Slice {
    pub label: String,
    pub count: i64,
}

#[derive(Serialize)]
pub struct Composition {
    #[serde(rename = "type")]
    pub kind: Vec<Slice>,
    pub brand: Vec<Slice>,
    pub owner: Vec<Slice>,
}

#[derive(Serialize, Default, Clone, Copy)]
pub struct DocCounts {
    pub stnk: i64,
    pub kir: i64,
    pub insurance: i64,
}

#[derive(Serialize)]
pub struct ScheduleMonth {
    pub month: String,
    #[serde(flatten)]
    pub counts: DocCounts,
}

#[derive(Serialize)]
pub struct ExpirySchedule {
    pub overdue: DocCounts,
    pub months: Vec<ScheduleMonth>,
}

#[derive(Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct NearestDocument {
    pub vehicle_id: i64,
    pub plate: String,
    pub document: String,
    pub date: Date,
}

#[derive(db::FromRow)]
struct VehicleTotals {
    total: i64,
    active: i64,
}

#[derive(db::FromRow)]
struct DocumentTotals {
    due_soon: i64,
    overdue: i64,
}

#[derive(db::FromRow)]
struct BookingTotals {
    last30: i64,
    previous30: i64,
}

#[derive(db::FromRow)]
struct Counted {
    label: String,
    count: i64,
}

#[derive(db::FromRow)]
struct Bucket {
    doc: String,
    bucket: String,
    count: i64,
}

fn no_row() -> laravel::Error {
    laravel::Error::msg("an aggregate query returned no row")
}

fn days(date: Date, amount: i64) -> laravel::Result<Date> {
    Ok(date.checked_add(Span::new().days(amount))?)
}

fn months(date: Date, amount: i64) -> laravel::Result<Date> {
    Ok(date.checked_add(Span::new().months(amount))?)
}

fn month_key(date: Date) -> String {
    date.format("%Y-%m")
}

fn by_count(mut slices: Vec<Slice>) -> Vec<Slice> {
    slices.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    slices
}

fn owner_label(value: &str) -> String {
    match value {
        "private" => "Pribadi",
        "investor" => "Investor",
        "partnership" => "Kemitraan",
        other => other,
    }
    .to_owned()
}

/// Every figure is computed in the database with one aggregate query per section and counts only live vehicles
/// and bookings. `today` is the Jakarta business date.
pub async fn overview(today: Date) -> laravel::Result<Overview> {
    Ok(Overview {
        today: today.to_string(),
        kpi: kpi(today).await?,
        bookings_by_month: bookings_by_month(today).await?,
        composition: composition().await?,
        expiry_schedule: expiry_schedule(today).await?,
        nearest_expiring: nearest_expiring(today).await?,
    })
}

async fn kpi(today: Date) -> laravel::Result<Kpi> {
    let soon = days(today, 30)?;
    let window_start = days(today, -29)?;
    let previous_start = days(today, -59)?;
    let previous_end = days(today, -30)?;

    let vehicles = db::query!(
        "SELECT count(*) AS total, count(*) FILTER (WHERE is_active) AS active FROM vehicles WHERE deleted_at IS NULL"
    )
    .select_one_as::<VehicleTotals>()
    .await?
    .ok_or_else(no_row)?;

    let documents = db::query!(
        "SELECT count(*) FILTER (WHERE d >= {today} AND d <= {soon}) AS due_soon,
                count(*) FILTER (WHERE d < {today}) AS overdue
         FROM (SELECT registration_expired AS d FROM vehicles WHERE deleted_at IS NULL
               UNION ALL SELECT kir_expired FROM vehicles WHERE deleted_at IS NULL
               UNION ALL SELECT end_date FROM vehicles WHERE deleted_at IS NULL) documents"
    )
    .select_one_as::<DocumentTotals>()
    .await?
    .ok_or_else(no_row)?;

    let bookings = db::query!(
        "SELECT count(*) FILTER (WHERE b.booking_at BETWEEN {window_start} AND {today}) AS last30,
                count(*) FILTER (WHERE b.booking_at BETWEEN {previous_start} AND {previous_end}) AS previous30
         FROM bookings b JOIN vehicles v ON v.id = b.vehicle_id AND v.deleted_at IS NULL
         WHERE b.deleted_at IS NULL"
    )
    .select_one_as::<BookingTotals>()
    .await?
    .ok_or_else(no_row)?;

    let idle30 = db::query!(
        "SELECT count(*) FROM vehicles v
         WHERE v.deleted_at IS NULL AND v.is_active
           AND NOT EXISTS (SELECT 1 FROM bookings b WHERE b.vehicle_id = v.id AND b.deleted_at IS NULL
                           AND b.booking_at BETWEEN {window_start} AND {today})"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(Kpi {
        vehicles: ActiveTotal {
            active: vehicles.active,
            total: vehicles.total,
        },
        inactive: vehicles.total - vehicles.active,
        documents: Documents {
            due_soon: documents.due_soon,
            overdue: documents.overdue,
        },
        bookings: Bookings {
            last30: bookings.last30,
            previous30: bookings.previous30,
        },
        idle30,
    })
}

async fn bookings_by_month(today: Date) -> laravel::Result<Vec<MonthCount>> {
    let current = today.first_of_month();
    let start = months(current, -MONTHS_BACK)?;
    let end = months(current, 1)?;
    let rows = db::query!(
        "SELECT to_char(b.booking_at, 'YYYY-MM') AS label, count(*) AS count
         FROM bookings b JOIN vehicles v ON v.id = b.vehicle_id AND v.deleted_at IS NULL
         WHERE b.deleted_at IS NULL AND b.booking_at >= {start} AND b.booking_at < {end}
         GROUP BY 1"
    )
    .select_as::<Counted>()
    .await?;
    let counts: HashMap<String, i64> = rows.into_iter().map(|row| (row.label, row.count)).collect();

    (0..=MONTHS_BACK)
        .map(|offset| {
            let month = month_key(months(start, offset)?);
            let count = counts.get(&month).copied().unwrap_or(0);
            Ok(MonthCount { month, count })
        })
        .collect()
}

async fn composition() -> laravel::Result<Composition> {
    let kind = db::query!(
        "SELECT COALESCE(t.name, 'Tanpa tipe') AS label, count(*) AS count
         FROM vehicles v LEFT JOIN vehicle_types t ON t.id = v.vehicle_type_id
         WHERE v.deleted_at IS NULL GROUP BY 1"
    )
    .select_as::<Counted>()
    .await?;
    let brand = db::query!(
        "SELECT m.name AS label, count(*) AS count
         FROM vehicles v JOIN manufactures m ON m.id = v.manufacture_id
         WHERE v.deleted_at IS NULL GROUP BY 1"
    )
    .select_as::<Counted>()
    .await?;
    let owner = db::query!(
        "SELECT v.ownership::text AS label, count(*) AS count FROM vehicles v WHERE v.deleted_at IS NULL GROUP BY 1"
    )
    .select_as::<Counted>()
    .await?;

    let slices = |rows: Vec<Counted>, map: fn(String) -> String| {
        by_count(
            rows.into_iter()
                .map(|row| Slice {
                    label: map(row.label),
                    count: row.count,
                })
                .collect(),
        )
    };
    let mut brand = slices(brand, |label| label);
    if brand.len() > BRAND_SLICES {
        let other: i64 = brand.split_off(BRAND_SLICES).iter().map(|slice| slice.count).sum();
        brand.push(Slice {
            label: "Lainnya".to_owned(),
            count: other,
        });
    }

    Ok(Composition {
        kind: slices(kind, |label| label),
        brand,
        owner: slices(owner, |label| owner_label(&label)),
    })
}

async fn expiry_schedule(today: Date) -> laravel::Result<ExpirySchedule> {
    let first = today.first_of_month();
    let horizon = months(first, SCHEDULE_MONTHS)?;
    let rows = db::query!(
        "SELECT doc, bucket, count(*) AS count FROM (
            SELECT 'stnk' AS doc,
                   CASE WHEN registration_expired < {today} THEN 'overdue' ELSE to_char(registration_expired, 'YYYY-MM') END AS bucket
            FROM vehicles WHERE deleted_at IS NULL AND registration_expired < {horizon}
            UNION ALL
            SELECT 'kir', CASE WHEN kir_expired < {today} THEN 'overdue' ELSE to_char(kir_expired, 'YYYY-MM') END
            FROM vehicles WHERE deleted_at IS NULL AND kir_expired < {horizon}
            UNION ALL
            SELECT 'insurance', CASE WHEN end_date < {today} THEN 'overdue' ELSE to_char(end_date, 'YYYY-MM') END
            FROM vehicles WHERE deleted_at IS NULL AND end_date < {horizon}
         ) documents GROUP BY doc, bucket"
    )
    .select_as::<Bucket>()
    .await?;

    let mut overdue = DocCounts::default();
    let mut per_month: HashMap<String, DocCounts> = HashMap::new();
    for row in rows {
        let target = if row.bucket == "overdue" {
            &mut overdue
        } else {
            per_month.entry(row.bucket).or_default()
        };
        match row.doc.as_str() {
            "stnk" => target.stnk += row.count,
            "kir" => target.kir += row.count,
            _ => target.insurance += row.count,
        }
    }

    let months = (0..SCHEDULE_MONTHS)
        .map(|offset| {
            let month = month_key(months(first, offset)?);
            let counts = per_month.get(&month).copied().unwrap_or_default();
            Ok(ScheduleMonth { month, counts })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(ExpirySchedule { overdue, months })
}

async fn nearest_expiring(today: Date) -> laravel::Result<Vec<NearestDocument>> {
    db::query!(
        "SELECT id AS vehicle_id, plate, doc AS document, d AS date FROM (
            SELECT id, plate, 'stnk' AS doc, registration_expired AS d FROM vehicles WHERE deleted_at IS NULL
            UNION ALL SELECT id, plate, 'kir', kir_expired FROM vehicles WHERE deleted_at IS NULL
            UNION ALL SELECT id, plate, 'insurance', end_date FROM vehicles WHERE deleted_at IS NULL
         ) documents
         WHERE d >= {today}
         ORDER BY d, plate, doc
         LIMIT {NEAREST}"
    )
    .select_as::<NearestDocument>()
    .await
}
