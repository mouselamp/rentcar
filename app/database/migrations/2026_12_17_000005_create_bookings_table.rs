use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.string("code").length(20).unique();
            table.foreign_id("vehicle_id").constrained().restrict_on_delete();
            table.date("booking_at");
            table.timestamps();
            table.soft_deletes();
            table.index(["vehicle_id"]);
            table.index(["vehicle_id", "booking_at"]);
        })
        .await
}
