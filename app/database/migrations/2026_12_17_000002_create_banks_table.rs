use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("banks", |table| {
            table.id();
            table.string("code").length(20).unique();
            table.string("name");
            table.string("branch_name");
            table.text("description").nullable();
            table.timestamps();
            table.soft_deletes();
            table.big_integer("created_by").nullable();
            table.big_integer("updated_by").nullable();
            table.big_integer("deleted_by").nullable();
        })
        .await?;
    tx.query("CREATE SEQUENCE bank_code_seq").statement().await?;
    Ok(())
}
