use crate::*;
use anyhow::*;
use helpers::*;
use protocol::{
    payload::{ColumnValue, InsertDataIn},
    row_col::Col,
    *,
};
use web_internal_db::db_helper;

pub async fn seed_db() -> Result<()> {
    let table_exists = does_table_exist(TABLE_NAME_CONTENT.to_string()).await?;
    if !table_exists {
        let _ = create_tables_and_seed().await?;
    }
    leptos::logging::log!("{}", table_exists);
    Ok(())
}

mod helpers {
    use protocol::{
        new_table::{ColumnDef, ColumnType, ForeignKeyDef},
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

        seed_pages_table().await?;
        seed_content_table().await?;

        Ok(())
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
            new_table::default_col(ColumnType::Blob, COLNAME_EMBED_BLOB),
            new_table::not_null_col(ColumnType::Text, COLNAME_PAGE_ID),
        ];
        let create_table_in = CreateForeignTableIn {
            table_name: TABLE_NAME_EMBED.to_string(),
            columns,
            foreign_keys: vec![fk_to_page_id(COLNAME_PAGE_ID)],
        };

        db_helper::create_foreign_table(create_table_in).await?;
        Ok(())
    }

    async fn seed_pages_table() -> Result<()> {
        for page_id in [PAGE_ID_RECIPE, PAGE_ID_SLEEP, PAGE_ID_OUTSIDE] {
            db_helper::insert_data(InsertDataIn {
                table_name: TABLE_NAME_PAGE.to_string(),
                values: vec![ColumnValue {
                    column_name: COLNAME_PAGE_ID.to_string(),
                    value: Col::Text(page_id.to_string()),
                }],
            })
            .await?;
        }
        Ok(())
    }
    async fn seed_content_table() -> Result<()> {
        let blocks: &[(&str, &str)] = &[
            // recipe page
            (
                PAGE_ID_RECIPE,
                "Ingredients: 2 cups flour, 1 cup sugar, 3 eggs, 1/2 cup butter, 1 tsp vanilla, 1 cup milk.",
            ),
            (
                PAGE_ID_RECIPE,
                "Preheat oven to 350F. Grease a 9-inch round pan.",
            ),
            (
                PAGE_ID_RECIPE,
                "Whisk dry ingredients together. In a separate bowl, cream butter and sugar, then beat in eggs one at a time.",
            ),
            (
                PAGE_ID_RECIPE,
                "Alternate adding dry ingredients and milk. Pour the batter into the pan.",
            ),
            (
                PAGE_ID_RECIPE,
                "Bake 30-35 minutes until a toothpick comes out clean. Cool before frosting.",
            ),
            // sleep page
            (
                PAGE_ID_SLEEP,
                "Aim for 7-9 hours of sleep per night. Consistency matters more than total hours.",
            ),
            (
                PAGE_ID_SLEEP,
                "Go to bed and wake up at the same time every day, even on weekends.",
            ),
            (
                PAGE_ID_SLEEP,
                "Avoid screens for 60 minutes before bed. Blue light delays melatonin release.",
            ),
            (
                PAGE_ID_SLEEP,
                "Keep your bedroom cool, dark, and quiet. 65-68F is ideal.",
            ),
            (
                PAGE_ID_SLEEP,
                "No caffeine after 2pm. Its half-life is about 5 hours.",
            ),
            // outside page
            (
                PAGE_ID_OUTSIDE,
                "Aim for at least 30 minutes outside every day, ideally in the morning.",
            ),
            (
                PAGE_ID_OUTSIDE,
                "Morning sunlight sets your circadian rhythm and improves sleep at night.",
            ),
            (
                PAGE_ID_OUTSIDE,
                "Even on cloudy days, outdoor light is 10x brighter than indoor light.",
            ),
            (
                PAGE_ID_OUTSIDE,
                "Walk, garden, or just sit on a bench. Movement helps but being outside is what matters.",
            ),
            (
                PAGE_ID_OUTSIDE,
                "Layer up and go out anyway when it is cold. Cold air and daylight both lift mood.",
            ),
        ];

        for (page_id, content) in blocks {
            db_helper::insert_data(InsertDataIn {
                table_name: TABLE_NAME_CONTENT.to_string(),
                values: vec![
                    ColumnValue {
                        column_name: COLNAME_CONTENT.to_string(),
                        value: Col::Text(content.to_string()),
                    },
                    ColumnValue {
                        column_name: COLNAME_PAGE_ID.to_string(),
                        value: Col::Text(page_id.to_string()),
                    },
                ],
            })
            .await?;
        }
        Ok(())
    }
}
