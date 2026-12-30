use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("employee");
            table.boolean("is_active").default(true);
            table.index("role");
        })
        .await
}
