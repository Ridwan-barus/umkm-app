use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::handlers::agent_runs;
use crate::http::handlers::draft_materials;
use crate::http::handlers::product_reviews;
use crate::http::handlers::products;
use crate::http::handlers::tenants;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // crud data model
    resource!(tenants);
    resource!(products);
    resource!(product_reviews);
    resource!(draft_materials);
    resource!(agent_runs);
}
