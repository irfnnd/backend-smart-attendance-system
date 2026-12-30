use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("work_schedules", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
