use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("work_schedule_days", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("work_schedule_id")
                .references("work_schedules")
                .cascade_on_delete();
            table.integer("day_of_week");
            table.boolean("is_working_day").default(true);
            table.time("start_time").nullable();
            table.time("end_time").nullable();
            table.time("break_start").nullable();
            table.time("break_end").nullable();
            table.timestamps();

            table.unique(["work_schedule_id", "day_of_week"]);
        })
        .await
}
