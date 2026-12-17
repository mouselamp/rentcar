use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vehicles", |table| {
            table.id();
            table.string("code").length(20).unique();
            table.string("plate").index();
            table.enumeration("ownership", ["private", "investor", "partnership"]);
            table.foreign_id("manufacture_id").constrained().restrict_on_delete();
            table.foreign_id("variant_id").constrained().restrict_on_delete();
            table.foreign_id("vehicle_type_id").nullable().constrained().restrict_on_delete();
            table.integer("fuel_capacity").nullable();
            table.string("chassis_number").nullable();
            table.string("engine_number").nullable();
            table.string("color").nullable();
            table.date("manufacture_date").nullable();
            table.date("operate_start").nullable();
            table.boolean("is_active").default(true);
            table.text("inactive_reason").nullable();
            table.string("registration_number");
            table.string("registration_name");
            table.date("registration_expired");
            table.text("registration_address").nullable();
            table.string("ownership_number").nullable();
            table.date("kir_expired").nullable();
            table.big_integer("last_km").nullable();
            table.date("last_km_date").nullable();
            table.string("gps_number").nullable();
            table.foreign_id("insurance_id").nullable().constrained().restrict_on_delete();
            table.string("polis_number").nullable();
            table.date("start_date").nullable();
            table.date("end_date").nullable();
            table.foreign_id("insurance_type_id").nullable().constrained().restrict_on_delete();
            table.decimal("premi", 15, 2).nullable();
            table.boolean("insurance_status").default(true);
            table.timestamps();
            table.soft_deletes();
            table.big_integer("created_by").nullable();
            table.big_integer("updated_by").nullable();
            table.big_integer("deleted_by").nullable();
            table.index(["manufacture_id"]);
            table.index(["variant_id"]);
            table.index(["vehicle_type_id"]);
            table.index(["insurance_id"]);
            table.index(["insurance_type_id"]);
        })
        .await?;
    tx.query("CREATE SEQUENCE vehicle_code_seq").statement().await?;
    Ok(())
}
