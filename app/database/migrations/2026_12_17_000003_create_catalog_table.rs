use laravel::db::{Transaction, schema::Blueprint};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for name in ["manufactures", "vehicle_types", "insurances", "insurance_types"] {
        tx.schema().create(name, catalog_columns).await?;
    }

    tx.schema()
        .create("variants", |table| {
            catalog_columns(table);
            table.foreign_id("manufacture_id").constrained().restrict_on_delete();
            table.index(["manufacture_id"]);
        })
        .await
}

fn catalog_columns(table: &mut Blueprint) {
    table.id();
    table.string("code").length(20).unique();
    table.string("name");
    table.text("description").nullable();
    table.timestamps();
    table.soft_deletes();
    table.big_integer("created_by").nullable();
    table.big_integer("updated_by").nullable();
    table.big_integer("deleted_by").nullable();
}
