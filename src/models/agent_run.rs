use laravel::{model::model, time::Timestamp};
use serde_json::Value;

// use crate::models::TenantScope;

#[model]
pub struct AgentRun {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub run_type: String,
    pub model: String,
    pub prompt_version: String,
    pub status: String,
    pub request_id: Option<String>,
    pub token_usage: Option<i32>,
    pub error_code: Option<String>,
    pub output_json: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

// pub struct AgentRunPolicy;
//
// #[policy]
// impl AgentRunPolicy {
//     pub fn access(&self, scope: TenantScope, run: &AgentRun) -> bool {
//         scope.tenant_id == run.tenant_id
//     }
// }
