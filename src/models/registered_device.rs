use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Employee;

#[model]
pub struct RegisteredDevice {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub device_identifier: String,
    pub platform: String,
    pub device_name: Option<String>,
    pub app_version: Option<String>,
    #[default]
    pub status: String,
    pub last_seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
}

#[factory(RegisteredDevice)]
pub struct RegisteredDeviceFactory;

impl RegisteredDeviceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RegisteredDevice> {
        create!(RegisteredDevice {
            employee: Employee::factory(),
            device_identifier: fake.unique().alphanumeric(20),
            platform: *fake.pick(&["android", "ios"]),
            device_name: fake.word(),
            app_version: "1.0.0",
            last_seen_at: laravel::now(),
        })
    }

    pub fn revoked(self) -> Self {
        self.state(|device, _| device.status("revoked"))
    }
}
