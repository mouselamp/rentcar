use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::reports::dashboard;
use crate::support::calendar;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let overview = dashboard::overview(calendar::today()?).await?;
    head::merge(Head::new().title("Dashboard"));
    Ok(inertia::render(
        "dashboard",
        props! {
            today => overview.today,
            kpi => overview.kpi,
            "bookingsByMonth" => overview.bookings_by_month,
            composition => overview.composition,
            "expirySchedule" => overview.expiry_schedule,
            "nearestExpiring" => overview.nearest_expiring,
        },
    ))
}
