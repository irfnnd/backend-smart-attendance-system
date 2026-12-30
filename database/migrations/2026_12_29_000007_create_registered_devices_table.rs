use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("registered_devices", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("employee_id")
                .references("employees")
                .cascade_on_delete();
            table.string("device_identifier").unique();
            table.string("platform");
            table.string("device_name").nullable();
            table.string("app_version").nullable();
            table.string("status").default("active");
            table.timestamp("last_seen_at").nullable();
            table.timestamps();

            table.index("status");
        })
        .await
}
