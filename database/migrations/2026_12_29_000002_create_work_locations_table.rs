use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("work_locations", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.text("address").nullable();
            table.double("latitude");
            table.double("longitude");
            table.integer("radius_meters");
            table.string("timezone").default("Asia/Jakarta");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
