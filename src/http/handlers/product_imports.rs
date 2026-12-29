use std::io;

use laravel::prelude::*;
use uuid::Uuid;

use crate::actions::product_imports::validate_upload_meta;
use crate::jobs::process_product_import::ProcessProductImport;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProductImport {
    #[validate(required)]
    pub file: laravel::http::UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreProductImport>,
) -> laravel::Result<Redirect> {
    let filename = form.file.client_name();
    let bytes = form.file.bytes().await?;

    validate_upload_meta(&filename, bytes.len()).map_err(|msg| io::Error::new(io::ErrorKind::InvalidInput, msg))?;

    let batch_id = Uuid::new_v4().to_string();

    ProcessProductImport {
        tenant_id: user.id,
        batch_id,
        filename: filename.to_string(),
        bytes,
    }
    .dispatch()
    .await?;

    // inertia::flash("Import Excel/CSV queued for processing.");

    Ok(redirect!(crate::http::handlers::products::index))
}
