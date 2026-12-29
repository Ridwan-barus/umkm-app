use laravel::numeric::Decimal;
use serde::Serialize;

pub const MAX_IMPORT_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct RowImportError {
    pub row: usize,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedProductRow {
    pub marketplace: String,
    pub title: String,
    pub price: Decimal,
    pub rating: Option<Decimal>,
    pub sales_count: i32,
    pub specs_json: Option<serde_json::Value>,
    pub variants_json: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct ParsedImportBatch {
    pub rows: Vec<NormalizedProductRow>,
    pub errors: Vec<RowImportError>,
}

pub fn validate_upload_meta(filename: &str, byte_len: usize) -> Result<(), String> {
    if byte_len == 0 {
        return Err("Uploaded file is empty.".to_string());
    }

    if byte_len > MAX_IMPORT_BYTES {
        return Err("File exceeds 2 MB limit.".to_string());
    }

    let lower = filename.to_ascii_lowercase();
    if !lower.ends_with(".csv") && !lower.ends_with(".xlsx") {
        return Err("Only .csv and .xlsx files are supported.".to_string());
    }

    Ok(())
}

pub fn parse_csv_bytes(bytes: &[u8]) -> Result<ParsedImportBatch, String> {
    let content = std::str::from_utf8(bytes).map_err(|_| "File must be valid UTF-8 CSV content.".to_string())?;

    let mut lines = content.lines();
    let header_line = lines.next().ok_or("CSV header row is missing.")?;
    let headers: Vec<String> = split_csv_line(header_line)
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();

    for required in ["title", "marketplace", "price"] {
        if !headers.iter().any(|h| h == required) {
            return Err(format!("Missing required column: {required}"));
        }
    }

    let mut rows = Vec::new();
    let mut errors = Vec::new();

    for (idx, line) in lines.enumerate() {
        let row_num = idx + 2;
        if line.trim().is_empty() {
            continue;
        }

        let cols = split_csv_line(line);
        let get = |name: &str| -> String {
            headers
                .iter()
                .position(|h| h == name)
                .and_then(|i| cols.get(i))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };

        let title = get("title");
        if title.is_empty() {
            errors.push(RowImportError {
                row: row_num,
                field: "title".to_string(),
                message: "Title is required.".to_string(),
            });
            continue;
        }

        let marketplace = normalize_marketplace(&get("marketplace"));
        if marketplace.is_empty() {
            errors.push(RowImportError {
                row: row_num,
                field: "marketplace".to_string(),
                message: "Marketplace is required.".to_string(),
            });
            continue;
        }

        let price = match parse_decimal(&get("price")) {
            Ok(v) if v >= Decimal::from(0) => v,
            _ => {
                errors.push(RowImportError {
                    row: row_num,
                    field: "price".to_string(),
                    message: "Price must be a non-negative number.".to_string(),
                });
                continue;
            }
        };

        let rating = match get("rating").as_str() {
            "" => None,
            raw => match parse_decimal(raw) {
                Ok(r) if r >= Decimal::from(0) && r <= Decimal::from(5) => Some(r),
                _ => {
                    errors.push(RowImportError {
                        row: row_num,
                        field: "rating".to_string(),
                        message: "Rating must be between 0 and 5.".to_string(),
                    });
                    continue;
                }
            },
        };

        let sales_count = match get("sales_count").as_str() {
            "" => 0,
            raw => match raw.parse::<i32>() {
                Ok(n) if n >= 0 => n,
                _ => {
                    errors.push(RowImportError {
                        row: row_num,
                        field: "sales_count".to_string(),
                        message: "Sales count must be a non-negative integer.".to_string(),
                    });
                    continue;
                }
            },
        };

        let specs_json = parse_optional_json(&get("specs_json"));
        let variants_json = parse_optional_json(&get("variants_json"));

        rows.push(NormalizedProductRow {
            marketplace,
            title,
            price,
            rating,
            sales_count,
            specs_json,
            variants_json,
        });
    }

    Ok(ParsedImportBatch { rows, errors })
}

fn normalize_marketplace(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "shopee" => "shopee".to_string(),
        "tiktok" | "tiktok shop" | "tiktok_shop" => "tiktok".to_string(),
        "tokopedia" | "tokped" => "tokopedia".to_string(),
        other => other.to_string(),
    }
}

fn parse_decimal(raw: &str) -> Result<Decimal, ()> {
    let cleaned = raw.replace(',', "").trim().to_string();
    cleaned.parse::<Decimal>().map_err(|_| ())
}

fn parse_optional_json(raw: &str) -> Option<serde_json::Value> {
    if raw.is_empty() {
        return None;
    }
    serde_json::from_str(raw).ok()
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;

    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(cur.clone());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur);
    out
}
