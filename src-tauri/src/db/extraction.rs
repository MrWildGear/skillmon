use std::collections::HashMap;

use anyhow::Result;
use serde::Serialize;
use sqlx::{FromRow, QueryBuilder, Row, Sqlite};
use typeshare::typeshare;

use super::app_settings::{delete_app_setting, get_app_setting, set_app_setting};
use super::Pool;
use crate::ts_types::i64_ts;

const DEFAULT_MASTER_PLAN_KEY: &str = "extraction_default_master_plan_id";
const DEFAULT_EXTRACTION_PLAN_KEY: &str = "extraction_default_extraction_plan_id";

#[derive(Debug, Clone, Default, FromRow)]
pub struct ExtractionSettings {
    pub master_plan_id: Option<i64>,
    pub extraction_plan_id: Option<i64>,
    pub last_notified_extractions: i64,
}

/// App-wide plans used by any character that hasn't chosen its own.
#[typeshare]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ExtractionDefaults {
    pub master_plan_id: Option<i64_ts>,
    pub extraction_plan_id: Option<i64_ts>,
}

/// A character's plans after falling back to the defaults, alongside its own choices.
#[derive(Debug, Clone, Default)]
pub struct EffectiveExtractionSettings {
    pub master_plan_id: Option<i64>,
    pub extraction_plan_id: Option<i64>,
    pub own: ExtractionSettings,
}

async fn get_default_plan_id(pool: &Pool, key: &str) -> Result<Option<i64>> {
    let Some(plan_id) = get_app_setting(pool, key)
        .await?
        .and_then(|v| v.parse::<i64>().ok())
    else {
        return Ok(None);
    };
    // app_settings has no foreign key, so a deleted plan must be ignored here.
    let exists = sqlx::query_scalar::<_, i64>("SELECT plan_id FROM skill_plans WHERE plan_id = ?")
        .bind(plan_id)
        .fetch_optional(pool)
        .await?
        .is_some();
    Ok(exists.then_some(plan_id))
}

async fn set_default_plan_id(pool: &Pool, key: &str, plan_id: Option<i64>) -> Result<()> {
    match plan_id {
        Some(id) => set_app_setting(pool, key, &id.to_string()).await,
        None => delete_app_setting(pool, key).await,
    }
}

pub async fn get_extraction_defaults(pool: &Pool) -> Result<ExtractionDefaults> {
    Ok(ExtractionDefaults {
        master_plan_id: get_default_plan_id(pool, DEFAULT_MASTER_PLAN_KEY).await?,
        extraction_plan_id: get_default_plan_id(pool, DEFAULT_EXTRACTION_PLAN_KEY).await?,
    })
}

pub async fn set_extraction_defaults(pool: &Pool, defaults: ExtractionDefaults) -> Result<()> {
    set_default_plan_id(pool, DEFAULT_MASTER_PLAN_KEY, defaults.master_plan_id).await?;
    set_default_plan_id(
        pool,
        DEFAULT_EXTRACTION_PLAN_KEY,
        defaults.extraction_plan_id,
    )
    .await
}

/// A character's NULL plan means "use the default", so a deleted own plan falls back too.
pub async fn get_effective_extraction_settings(
    pool: &Pool,
    character_id: i64,
) -> Result<EffectiveExtractionSettings> {
    let own = get_extraction_settings(pool, character_id)
        .await?
        .unwrap_or_default();
    let defaults = get_extraction_defaults(pool).await?;
    Ok(EffectiveExtractionSettings {
        master_plan_id: own.master_plan_id.or(defaults.master_plan_id),
        extraction_plan_id: own.extraction_plan_id.or(defaults.extraction_plan_id),
        own,
    })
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
