use laravel::auth::Authenticated;
use laravel::inertia::Inertia;
use laravel::prelude::*;
use laravel::time::Dates;
use spatie_pdf::{Format, PAGE_NUMBER, PdfFactory, TOTAL_PAGES};

use crate::models::User;
use crate::reports::vehicle_status::{self, PDF_ROW_LIMIT, VehicleStatusFilters};
use crate::support::calendar;

const FOOTER_STYLE: &str = "font-family: sans-serif; font-size: 10px; color: #475569; width: 100%; text-align: center;";

pub async fn show(
    Authenticated(user): Authenticated<User>,
    pdf: Inject<PdfFactory>,
    inertia: Inertia,
    Query(filters): Query<VehicleStatusFilters>,
) -> laravel::Result<Response> {
    let filters = filters.normalized();
    let today = calendar::today()?;
    let rows = vehicle_status::all(&filters, today).await?;

    if rows.len() > PDF_ROW_LIMIT {
        return Ok(inertia
            .flash(
                "error",
                format!(
                    "PDF dibatasi 1.000 baris; hasil filter ini {} baris. Persempit filter atau unduh XLSX.",
                    rows.len()
                ),
            )
            .back()
            .into_response());
    }

    let options = vehicle_status::options().await?;
    let printed_at = laravel::now().in_tz(calendar::TIMEZONE)?.format("%d/%m/%Y %H.%M WIB");
    let data = vehicle_status::pdf_data(&rows, &filters, today, &printed_at, &user.username, &options);

    let response = pdf
        .view("pdfs.vehicle-status", data)
        .format(Format::A4)
        .landscape()
        .footer_html(format!(
            "<div style=\"{FOOTER_STYLE}\">Halaman {PAGE_NUMBER} dari {TOTAL_PAGES}</div>"
        ))
        .name(format!("status-armada-{}.pdf", today.format("%Y%m%d")))
        .download()
        .to_response()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    Ok(response)
}
