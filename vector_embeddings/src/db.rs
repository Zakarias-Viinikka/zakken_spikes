use anyhow::*;
use helpers::*;
use protocol::{
    payload::{GetDataIn, SelectArgument},
    *,
};
use web_internal_db::db_helper;

const TABLE_NAME_PAGE: &'static str = "page_table";
const COLNAME_PAGE_ID: &'static str = "page_id";

const TABLE_NAME_CONTENT: &'static str = "content_table";
const COLNAME_CONTENT: &'static str = "content";

const TABLE_NAME_EMBEDD: &'static str = "blob_table";
const COLNAME_EMBEDD_BLOB: &'static str = "blob";

pub async fn seed_db() -> Result<()> {
    let table_exists = does_table_exist(TABLE_NAME_CONTENT.to_string()).await?;
    if !table_exists {
        let _ = create_tables_and_seed().await?;
    }

    /*let get_data_in = GetDataIn {
        table_name: TABLE_NAME.to_string(),
        arguments: payload::SelectArguments::Single(SelectArgument::All),
        columns_to_read: vec!["".to_string()],
    };
    let out_result = db_helper::get_data(get_data_in)
        .await
        .map_err(|err| anyhow!(err.to_string()))?
        .rows;*/

    leptos::logging::log!("{}", table_exists);
    Ok(())
}

mod helpers {
    use protocol::{
        new_table::{
            ColumnDef, ColumnType, ForeignKeyDef, default_col, not_null_unique_col,
        },
        payload::{CheckTableIn, CheckTableOut, CreateForeignTableIn, CreateTableIn},
    };

    use super::*;
    pub async fn does_table_exist(table_name: String) -> Result<bool> {
        let check_table_in = CheckTableIn { table_name };
        let out_result: CheckTableOut = db_helper::check_table(check_table_in).await?;

        Ok(!out_result.columns.is_empty())
    }

    pub async fn create_tables_and_seed() -> Result<()> {
        create_pages_table().await?;
        create_content_table().await?;
        create_vector_embeddings_table().await?;

        todo!()
    }

    fn fk_to_page_id(column_name: &str) -> ForeignKeyDef {
        ForeignKeyDef {
            column_name: column_name.to_string(),
            referenced_table_name: TABLE_NAME_PAGE.to_string(),
            referenced_column_name: COLNAME_PAGE_ID.to_string(),
        }
    }

    async fn create_pages_table() -> Result<()> {
        let columns: Vec<ColumnDef> = vec![
            new_table::id_column(),
            new_table::not_null_unique_col(ColumnType::Text, COLNAME_PAGE_ID),
        ];
        let create_table_in = CreateTableIn {
            table_name: TABLE_NAME_PAGE.to_string(),
            columns,
        };

        db_helper::create_table(create_table_in).await?;
        Ok(())
    }

    async fn create_content_table() -> Result<()> {
        let columns: Vec<ColumnDef> = vec![
            new_table::id_column(),
            new_table::default_col(ColumnType::Text, COLNAME_CONTENT),
            new_table::not_null_col(ColumnType::Text, COLNAME_PAGE_ID),
        ];
        let create_table_in = CreateForeignTableIn {
            table_name: TABLE_NAME_CONTENT.to_string(),
            columns,
            foreign_keys: vec![fk_to_page_id(COLNAME_PAGE_ID)],
        };

        db_helper::create_foreign_table(create_table_in).await?;
        Ok(())
    }

    async fn create_vector_embeddings_table() -> Result<()> {
        let columns: Vec<ColumnDef> = vec![
            new_table::id_column(),
            new_table::default_col(ColumnType::Blob, COLNAME_EMBEDD_BLOB),
            new_table::not_null_col(ColumnType::Text, COLNAME_PAGE_ID),
        ];
        let create_table_in = CreateForeignTableIn {
            table_name: TABLE_NAME_EMBEDD.to_string(),
            columns,
            foreign_keys: vec![fk_to_page_id(COLNAME_PAGE_ID)],
        };

        db_helper::create_foreign_table(create_table_in).await?;
        Ok(())
    }
}