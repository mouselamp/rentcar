use laravel::http::File;
use laravel::prelude::*;
use laravel::time::Dates;

use crate::reports::vehicle_status::{self, VehicleStatusFilters};
use crate::support::calendar;

pub async fn show(Query(filters): Query<VehicleStatusFilters>) -> laravel::Result<File> {
    let filters = filters.normalized();
    let today = calendar::today()?;
    let rows = vehicle_status::all(&filters, today).await?;

    let directory = laravel::config().app.storage_path("exports");
    tokio::fs::create_dir_all(&directory).await?;
    let path = directory.join(format!("{}.xlsx", laravel::str::ulid()));
    vehicle_status::write_xlsx(&rows, &path)?;

    Ok(File::download(path)
        .name(format!("status-armada-{}.xlsx", today.format("%Y%m%d")))
        .delete_after_send())
}
