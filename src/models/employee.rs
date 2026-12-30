use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{
    EmployeeSchedule, RegisteredDevice, User, WorkLocation,
};

#[model]
pub struct Employee {
    pub id: Uuid,
    pub user_id: u64,
    pub employee_number: String,
    pub phone: Option<String>,
    pub department: Option<String>,
    pub position: Option<String>,
    pub hired_at: Option<Date>,
    pub work_location_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub work_location: BelongsTo<Option<WorkLocation>>,
    #[has_many]
    pub schedules: HasMany<EmployeeSchedule>,
    #[has_many]
    pub devices: HasMany<RegisteredDevice>,
}

#[factory(Employee)]
pub struct EmployeeFactory;

impl EmployeeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Employee> {
        create!(Employee {
            user: User::factory(),
            employee_number: fake.unique().alphanumeric(10),
            phone: fake.phone_number(),
            department: *fake.pick(&["Operasional", "Keuangan", "SDM", "Teknologi"]),
            position: *fake.pick(&["Staf", "Supervisor", "Manajer"]),
            hired_at: laravel::time::today(),
        })
    }
}
