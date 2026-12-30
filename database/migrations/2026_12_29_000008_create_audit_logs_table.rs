use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.uuid("id").primary();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("subject_type");
            table.string("subject_id");
            table.jsonb("metadata").nullable();
            table.ip_address("ip_address").nullable();
            table.timestamp("created_at").use_current();

            table.index(["subject_type", "subject_id"]);
        })
        .await
}
