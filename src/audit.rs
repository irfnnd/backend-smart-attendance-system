use std::net::IpAddr;

use laravel::model::create;
use serde_json::Value;

use crate::models::{AuditLog, User};

pub async fn record(
    actor: &User,
    action: &str,
    subject_type: &str,
    subject_id: impl ToString,
    metadata: Value,
    ip_address: Option<IpAddr>,
) -> laravel::Result<AuditLog> {
    create!(AuditLog {
        user_id: Some(actor.id),
        action,
        subject_type,
        subject_id: subject_id.to_string(),
        metadata: Some(metadata),
        ip_address,
    })
    .await
}
