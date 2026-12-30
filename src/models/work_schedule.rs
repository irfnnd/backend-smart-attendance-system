use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{EmployeeSchedule, WorkScheduleDay};

#[model]
pub struct WorkSchedule {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub days: HasMany<WorkScheduleDay>,
    #[has_many]
    pub employee_schedules: HasMany<EmployeeSchedule>,
}

#[factory(WorkSchedule)]
pub struct WorkScheduleFactory;

impl WorkScheduleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WorkSchedule> {
        create!(WorkSchedule {
            name: *fake.pick(&[
                "Reguler Pagi",
                "Reguler Siang",
                "Reguler Malam",
            ]),
            description: fake.sentence(),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|schedule, _| schedule.is_active(false))
    }
}
