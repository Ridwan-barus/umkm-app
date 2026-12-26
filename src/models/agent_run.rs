use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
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
    pub token_usage: Option<u32>,
    pub error_code: Option<String>,
    pub output_json: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct AgentRunProduct {
    pub id: u64,
    pub tenant_id: u64,
    pub agent_run_id: u64,
    pub product_id: u64,
}

#[factory(AgentRun)]
pub struct AgentRunFactory;

impl AgentRunFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AgentRun> {
        create!(AgentRun {
            tenant_id: fake.number(1..=1_000_000) as u64,
            product_id: fake.number(1..=1_000_000) as u64,
            run_type: "analysis",
            model: "Gemini Helium",
            prompt_version: "v1.2",
            status: "typing",
            request_id: None,
            token_usage: 0,
            error_code: None,
            output_json: None,
        })
    }
}

// pub struct AgentRunPolicy;
//
// #[policy]
// impl AgentRunPolicy {
//     pub fn access(&self, scope: TenantScope, run: &AgentRun) -> bool {
//         scope.tenant_id == run.tenant_id
//     }
// }
