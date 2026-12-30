use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employees", |table| {
            table.uuid("id").primary();
            table
                .foreign_id("user_id")
                .unique()
                .references("users")
                .cascade_on_delete();
            table.string("employee_number").unique();
            table.string("phone").nullable();
            table.string("department").nullable();
            table.string("position").nullable();
            table.date("hired_at").nullable();
            table
                .foreign_uuid("work_location_id")
                .nullable()
                .references("work_locations")
                .null_on_delete();
            table.timestamps();

            table.index("work_location_id");
        })
        .await
}
