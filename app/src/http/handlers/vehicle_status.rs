use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::reports::vehicle_status::{self, VehicleStatusFilters};
use crate::support::calendar;

pub async fn index(Query(filters): Query<VehicleStatusFilters>) -> laravel::Result<Page> {
    let filters = filters.normalized();
    let today = calendar::today()?;
    let rows = vehicle_status::page(&filters, today).await?;
    let options = vehicle_status::options().await?;

    head::merge(Head::new().title("Laporan Status Armada"));
    Ok(inertia::render(
        "reports/vehicle-status",
        props! { rows, filters, options, today => today.to_string() },
    ))
}
