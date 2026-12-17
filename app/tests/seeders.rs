use app::models::{Bank, Booking, User, Vehicle};
use app::seeders;
use app::support::calendar::today;
use laravel::testing::prelude::*;
use laravel::time::Span;

#[laravel::test]
async fn dev_seeder_creates_demo_data(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let admin = User::query().filter(User::username.eq("admin")).first_or_fail().await?;
    assert!(admin.is_active);
    assert!(laravel::hash::check("password", &admin.password).await);
    let inactive = User::query()
        .filter(User::username.eq("nonaktif"))
        .first_or_fail()
        .await?;
    assert!(!inactive.is_active);

    let banks = Bank::query().get().await?;
    assert_eq!(banks.len(), 12);
    assert_eq!(banks.iter().filter(|bank| bank.deleted_at.is_some()).count(), 1);
    let next_code = Bank::next_code().await?;
    assert!(banks.iter().all(|bank| bank.code < next_code));

    let today = today()?;
    let soon = today.checked_add(Span::new().days(30)).unwrap();
    let year_ago = today.checked_sub(Span::new().months(12)).unwrap();
    let vehicles = Vehicle::query().filter(Vehicle::is_not_deleted()).get().await?;
    assert_eq!(vehicles.len(), 30);
    assert!(vehicles.iter().any(|vehicle| vehicle.registration_expired < today));
    assert!(
        vehicles
            .iter()
            .any(|vehicle| { (today..=soon).contains(&vehicle.registration_expired) })
    );
    let bookings = Booking::query()
        .filter(Booking::is_not_deleted() & Booking::booking_at.ge(year_ago) & Booking::booking_at.le(today))
        .count()
        .await?;
    assert!(bookings > 0);
    Ok(())
}
