use crate::*;
use anyhow::*;
use helpers::*;
use protocol::{
    payload::{ColumnValue, InsertDataIn},
    row_col::Col,
    *,
};
use web_internal_db::db_helper;
pub async fn recalc_embeds() -> Result<()> {
    let table_name = TABLE_NAME_EMBED;

    db_helper::delete_all_rows(payload::DeleteAllRowsIn {
        table_name: table_name.into(),
    })
    .await
    .context("delete_all_rows on embed table")?;

    let pages = db_helper::get_data(payload::GetDataIn {
        table_name: TABLE_NAME_PAGE.into(),
        arguments: payload::SelectArguments::Single(payload::SelectArgument::All),
        columns_to_read: vec![COLNAME_PAGE_ID.into()],
    })
    .await
    .context("get_data on page table")?;

    for page in pages.rows.into_iter() {
        recalc_for_single_page(page).await?;
    }

    Ok(())
}

pub async fn semantic_search(query: String) -> Result<Vec<SemanticSearchResult>> {
    let query_blob = embed_blocks_via_server(vec![query]).await?;
    let query_vector = bytes_to_f32s(&query_blob);

    let stored = db_helper::get_data(payload::GetDataIn {
        table_name: TABLE_NAME_EMBED.into(),
        arguments: payload::SelectArguments::Single(payload::SelectArgument::All),
        columns_to_read: vec![COLNAME_PAGE_ID.into(), COLNAME_EMBED_BLOB.into()],
    })
    .await?;

    if stored.rows.is_empty() {
        return Err(anyhow!("no embeddings stored yet, click recalc first"));
    }

    let mut results = Vec::new();
    for row in stored.rows {
        let mut page_id = None;
        let mut blob = None;
        for col in row.cols {
            match col {
                Col::Text(s) => page_id = Some(s),
                Col::Blob(b) => blob = Some(b),
                _ => {}
            }
        }
        let (Some(page_id), Some(blob)) = (page_id, blob) else {
            return Err(anyhow!("embed row is missing page_id or blob"));
        };
        let page_vector = bytes_to_f32s(&blob);
        results.push(SemanticSearchResult {
            page_id,
            match_value: cosine_similarity(&query_vector, &page_vector) as f64,
        });
    }

    results.sort_by(|a, b| b.match_value.total_cmp(&a.match_value));
    Ok(results)
}

#[derive(Clone)]
pub struct SemanticSearchResult {
    pub page_id: String,
    pub match_value: f64,
}

mod helpers {
    use super::*;

    const EMBED_SERVER_URL: &str = "http://127.0.0.1:3000/embed";
    const EMBED_BLOB_BYTE_COUNT: usize = 384 * 4;

    pub async fn recalc_for_single_page(row: protocol::row_col::Row) -> Result<()> {
        let page_id = match row.cols.first() {
            Some(protocol::row_col::Col::Text(s)) => s.clone(),
            _ => return Err(anyhow!("row is missing page_id")),
        };

        let content_rows = db_helper::get_data(payload::GetDataIn {
            table_name: TABLE_NAME_CONTENT.into(),
            arguments: payload::SelectArguments::Single(payload::SelectArgument::XEqualY {
                x: COLNAME_PAGE_ID.into(),
                y: page_id.clone(),
            }),
            columns_to_read: vec![COLNAME_CONTENT.into()],
        })
        .await
        .context("get_data on content table")?;

        let mut blocks: Vec<String> = Vec::new();
        for r in content_rows.rows {
            if let Some(protocol::row_col::Col::Text(t)) = r.cols.first() {
                blocks.push(t.clone());
            }
        }

        if blocks.is_empty() {
            return Ok(());
        }

        let blob = embed_blocks_via_server(blocks).await?;

        db_helper::insert_data(InsertDataIn {
            table_name: TABLE_NAME_EMBED.into(),
            values: vec![
                ColumnValue {
                    column_name: COLNAME_EMBED_BLOB.into(),
                    value: Col::Blob(blob),
                },
                ColumnValue {
                    column_name: COLNAME_PAGE_ID.into(),
                    value: Col::Text(page_id),
                },
            ],
        })
        .await
        .context("insert_data on embed table")?;

        Ok(())
    }

    pub async fn embed_blocks_via_server(blocks: Vec<String>) -> Result<Vec<u8>> {
        let response = gloo_net::http::Request::post(EMBED_SERVER_URL)
            .json(&blocks)
            .map_err(|e| anyhow!("build embed request: {e}"))?
            .send()
            .await
            .map_err(|e| anyhow!("send embed request: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("embed server returned {status}: {text}"));
        }

        let bytes = response
            .binary()
            .await
            .map_err(|e| anyhow!("read embed response: {e}"))?;

        if bytes.len() != EMBED_BLOB_BYTE_COUNT {
            return Err(anyhow!(
                "embed server returned {} bytes, expected {EMBED_BLOB_BYTE_COUNT}",
                bytes.len()
            ));
        }

        Ok(bytes)
    }

    pub fn bytes_to_f32s(bytes: &[u8]) -> Vec<f32> {
        bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let norm_a = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm_a == 0.0 || norm_b == 0.0 {
            return 0.0;
        }
        dot / (norm_a * norm_b)
    }
}