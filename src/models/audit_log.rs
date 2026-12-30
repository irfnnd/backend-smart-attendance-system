use std::net::IpAddr;

use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<u64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: String,
    pub metadata: Option<Value>,
    pub ip_address: Option<IpAddr>,
    pub created_at: Timestamp,
}
