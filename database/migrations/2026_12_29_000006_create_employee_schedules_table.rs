use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employee_schedules", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("employee_id")
                .references("employees")
                .cascade_on_delete();
            table
                .foreign_uuid("work_schedule_id")
                .references("work_schedules")
                .restrict_on_delete();
            table.date("effective_from");
            table.date("effective_to").nullable();
            table.timestamps();

            table.unique(["employee_id", "effective_from"]);
        })
        .await
}
