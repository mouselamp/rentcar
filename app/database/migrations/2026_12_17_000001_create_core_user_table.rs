use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("core_user", |table| {
            table.id();
            table.string("username").unique();
            table.string("email").nullable();
            table.string("password");
            table.boolean("is_active").default(true);
            table.integer("count_login").default(0);
            table.timestamp("last_login").nullable();
            table.remember_token();
            table.timestamps();
        })
        .await
}
