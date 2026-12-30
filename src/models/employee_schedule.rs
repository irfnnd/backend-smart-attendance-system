use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Employee, WorkSchedule};

#[model]
pub struct EmployeeSchedule {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub work_schedule_id: Uuid,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
    #[belongs_to]
    pub work_schedule: BelongsTo<WorkSchedule>,
}

#[factory(EmployeeSchedule)]
pub struct EmployeeScheduleFactory;

impl EmployeeScheduleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<EmployeeSchedule> {
        create!(EmployeeSchedule {
            employee: Employee::factory(),
            work_schedule: WorkSchedule::factory(),
            effective_from: laravel::time::today(),
        })
    }
}
