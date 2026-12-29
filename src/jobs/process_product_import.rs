use laravel::model::create;
use laravel::queue::{Queueable, job};
use std::io;

use crate::actions::product_imports::{parse_csv_bytes, validate_upload_meta};
use crate::models::Product;

#[derive(Queueable)]
pub struct ProcessProductImport {
    pub tenant_id: u64,
    pub batch_id: String,
    pub filename: String,
    pub bytes: Vec<u8>,
}

#[job]
impl ProcessProductImport {
    pub async fn handle(self) -> laravel::Result<()> {
        validate_upload_meta(&self.filename, self.bytes.len())
            .map_err(|msg| io::Error::new(io::ErrorKind::InvalidInput, msg))?;

        let batch = if self.filename.to_ascii_lowercase().ends_with(".csv") {
            parse_csv_bytes(&self.bytes).map_err(|msg| io::Error::new(io::ErrorKind::InvalidData, msg))?
        } else {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "XLSX parser hook not yet wired in this build.",
            )
            .into());
        };

        for row in batch.rows {
            let _ = create!(Product {
                tenant_id: self.tenant_id,
                status: "published".to_string(),
                origin: "csv_import".to_string(),
                import_batch_id: Some(self.batch_id.clone()),
                marketplace: row.marketplace,
                title: row.title,
                price: row.price,
                estimated_hpp: None,
                estimated_fee_tax: None,
                estimated_margin_pct: None,
                rating: row.rating,
                sales_count: row.sales_count,
            })
            .await?;
        }

        Ok(())
    }
}
