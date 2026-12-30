use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Time;

use crate::models::WorkSchedule;

#[model]
pub struct WorkScheduleDay {
    pub id: Uuid,
    pub work_schedule_id: Uuid,
    pub day_of_week: i32,
    #[default]
    pub is_working_day: bool,
    pub start_time: Option<Time>,
    pub end_time: Option<Time>,
    pub break_start: Option<Time>,
    pub break_end: Option<Time>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub work_schedule: BelongsTo<WorkSchedule>,
}

#[factory(WorkScheduleDay)]
pub struct WorkScheduleDayFactory;

impl WorkScheduleDayFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WorkScheduleDay> {
        create!(WorkScheduleDay {
            work_schedule: WorkSchedule::factory(),
            day_of_week: fake.number(1..=7),
            is_working_day: true,
            start_time: "08:00".parse::<Time>().expect("valid time"),
            end_time: "17:00".parse::<Time>().expect("valid time"),
            break_start: "12:00".parse::<Time>().expect("valid time"),
            break_end: "13:00".parse::<Time>().expect("valid time"),
        })
    }
}
