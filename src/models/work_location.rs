use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Employee;

#[model]
pub struct WorkLocation {
    pub id: Uuid,
    pub name: String,
    pub address: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i32,
    #[default]
    pub timezone: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub employees: HasMany<Employee>,
}

#[factory(WorkLocation)]
pub struct WorkLocationFactory;

impl WorkLocationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WorkLocation> {
        create!(WorkLocation {
            name: fake.company(),
            address: fake.street_address(),
            latitude: fake.float(-6.5..=-5.5),
            longitude: fake.float(106.0..=108.0),
            radius_meters: 100,
            timezone: "Asia/Jakarta",
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|location, _| location.is_active(false))
    }
}
