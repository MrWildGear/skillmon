use std::collections::HashMap;

use anyhow::Result;
use sqlx::{FromRow, QueryBuilder, Row, Sqlite};

use super::Pool;

#[derive(Debug, Clone, Default, FromRow)]
pub struct ExtractionSettings {
    pub master_plan_id: Option<i64>,
    pub extraction_plan_id: Option<i64>,
    pub last_notified_extractions: i64,
}

#[derive(Debug, Clone)]
pub struct SkillNameAndGroup {
    pub name: String,
    pub group_name: String,
}

pub async fn get_extraction_settings(
    pool: &Pool,
    character_id: i64,
) -> Result<Option<ExtractionSettings>> {
    let settings = sqlx::query_as::<_, ExtractionSettings>(
        "SELECT master_plan_id, extraction_plan_id, last_notified_extractions
         FROM character_extraction_settings WHERE character_id = ?",
    )
    .bind(character_id)
    .fetch_optional(pool)
    .await?;
    Ok(settings)
}

pub async fn set_extraction_plans(
    pool: &Pool,
    character_id: i64,
    master_plan_id: Option<i64>,
    extraction_plan_id: Option<i64>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO character_extraction_settings (character_id, master_plan_id, extraction_plan_id)
         VALUES (?, ?, ?)
         ON CONFLICT(character_id) DO UPDATE SET
            master_plan_id = excluded.master_plan_id,
            extraction_plan_id = excluded.extraction_plan_id",
    )
    .bind(character_id)
    .bind(master_plan_id)
    .bind(extraction_plan_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_last_notified_extractions(
    pool: &Pool,
    character_id: i64,
    count: i64,
) -> Result<()> {
    sqlx::query(
        "UPDATE character_extraction_settings SET last_notified_extractions = ? WHERE character_id = ?",
    )
    .bind(count)
    .bind(character_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_skill_names_and_groups(
    pool: &Pool,
    skill_ids: &[i64],
) -> Result<HashMap<i64, SkillNameAndGroup>> {
    let mut result = HashMap::new();

    for chunk in skill_ids.chunks(100) {
        let mut query_builder: QueryBuilder<Sqlite> = QueryBuilder::new(
            "SELECT t.type_id, t.name, COALESCE(g.name, '') FROM sde_types t
             LEFT JOIN sde_groups g ON g.group_id = t.group_id
             WHERE t.type_id IN (",
        );
        let mut separated = query_builder.separated(", ");
        for skill_id in chunk {
            separated.push_bind(skill_id);
        }
        separated.push_unseparated(")");

        let rows = query_builder.build().fetch_all(pool).await?;
        for row in rows {
            result.insert(
                row.get::<i64, _>(0),
                SkillNameAndGroup {
                    name: row.get(1),
                    group_name: row.get(2),
                },
            );
        }
    }

    Ok(result)
}
