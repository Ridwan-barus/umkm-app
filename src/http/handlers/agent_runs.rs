// use laravel::http::{Created, NoContent};
// use laravel::model::{create, update};
// use laravel::prelude::*;
// use laravel::validation::Sometimes;
// use serde_json::Value;
//
// use crate::models::AgentRun;
//
// #[laravel::input(fills = AgentRun)]
// #[validate(anyone)]
// pub struct NewAgentRun {
//     #[validate(required)]
//     pub tenant_id: u64,
//     #[validate(required)]
//     pub product_id: u64,
//     #[validate(required, max_length(32))]
//     pub run_type: String,
//     #[validate(required, max_length(100))]
//     pub model: String,
//     #[validate(required, max_length(32))]
//     pub prompt_version: String,
//     #[validate(required, max_length(24))]
//     pub status: String,
//     pub request_id: Option<String>,
//     pub token_usage: Option<u32>,
//     pub error_code: Option<String>,
//     pub output_json: Option<Value>,
// }
//
// #[laravel::input(fills = AgentRun)]
// #[validate(anyone)]
// pub struct EditAgentRun {
//     pub status: Sometimes<String>,
//     pub token_usage: Sometimes<Option<u32>>,
//     pub error_code: Sometimes<Option<String>>,
//     pub output_json: Sometimes<Option<Value>>,
// }
//
// pub async fn index() -> laravel::Result<Json<Vec<AgentRun>>> {
//     let run = AgentRun::query()
//         .latest(AgentRun::created_at)
//         .order_by(AgentRun::id.desc())
//         .limit(50)
//         .get()
//         .await?;
//
//     Ok(Json(run))
// }
//
// pub async fn show(run: AgentRun) -> Json<AgentRun> {
//     Json(run)
// }
//
// pub async fn store(Valid(input): Valid<NewAgentRun>) -> laravel::Result<Created<AgentRun>> {
//     let run = create!(AgentRun { ..input }).await?;
//
//     Ok(Created(run))
// }
//
// pub async fn update(mut run: AgentRun, Valid(input): Valid<EditAgentRun>) -> laravel::Result<Json<AgentRun>> {
//     update!(run { ..input }).await?;
//
//     Ok(Json(run))
// }
//
// pub async fn destroy(run: AgentRun) -> laravel::Result<NoContent> {
//     run.delete().await?;
//
//     Ok(NoContent)
// }
