use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRunType {
    DraftGeneration,
    ProductAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRun {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub run_type: AgentRunType,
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
