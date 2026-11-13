use super::Pool;
use anyhow::Result;

pub async fn get_app_setting(pool: &Pool, key: &str) -> Result<Option<String>> {
    let value = sqlx::query_scalar::<_, String>("SELECT value FROM app_settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(value)
}

pub async fn set_app_setting(pool: &Pool, key: &str, value: &str) -> Result<()> {
    sqlx::query("INSERT OR REPLACE INTO app_settings (key, value) VALUES (?, ?)")
        .bind(key)
        .bind(value)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_app_setting(pool: &Pool, key: &str) -> Result<()> {
    sqlx::query("DELETE FROM app_settings WHERE key = ?")
        .bind(key)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_boolean_app_setting(pool: &Pool, key: &str) -> Result<bool> {
    Ok(get_app_setting(pool, key)
        .await?
        .map(|v| v == "true")
        .unwrap_or(false))
}

pub async fn set_boolean_app_setting(pool: &Pool, key: &str, value: bool) -> Result<()> {
    set_app_setting(pool, key, if value { "true" } else { "false" }).await
}

const EXPANDED_PLAN_GROUPS_KEY: &str = "expanded_plan_groups";

/// Returns the persisted list of expanded plan group ids, filtered to ids that
/// still exist in `plan_groups` so stale ids from another session are silently dropped.
/// Empty Vec = nothing expanded (also the default for a brand-new user).
pub async fn get_expanded_plan_groups(pool: &Pool) -> Result<Vec<i64>> {
    let Some(raw) = get_app_setting(pool, EXPANDED_PLAN_GROUPS_KEY).await? else {
        return Ok(Vec::new());
    };
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT group_id FROM plan_groups \
         WHERE group_id IN (SELECT CAST(value AS INTEGER) FROM json_each(?))",
    )
    .bind(&raw)
    .fetch_all(pool)
    .await?;
    Ok(existing)
}

pub async fn set_expanded_plan_groups(pool: &Pool, group_ids: &[i64]) -> Result<()> {
    let json = serde_json::to_string(group_ids)?;
    set_app_setting(pool, EXPANDED_PLAN_GROUPS_KEY, &json).await
}

const EXCLUDED_COMPARISON_CHARACTERS_KEY: &str = "excluded_comparison_characters";
const EXCLUDED_EXTRACTION_CHARACTERS_KEY: &str = "excluded_extraction_characters";

/// Returns persisted character ids excluded from the plan comparison tab,
/// filtered to ids that still exist in `characters` so stale ids drop silently.
/// Empty Vec = nothing excluded (default for new users).
pub async fn get_excluded_comparison_characters(pool: &Pool) -> Result<Vec<i64>> {
    get_excluded_characters(pool, EXCLUDED_COMPARISON_CHARACTERS_KEY).await
}

pub async fn set_excluded_comparison_characters(pool: &Pool, character_ids: &[i64]) -> Result<()> {
    set_excluded_characters(pool, EXCLUDED_COMPARISON_CHARACTERS_KEY, character_ids).await
}

/// Same as the plan comparison filter, but persisted separately so the two can differ.
pub async fn get_excluded_extraction_characters(pool: &Pool) -> Result<Vec<i64>> {
    get_excluded_characters(pool, EXCLUDED_EXTRACTION_CHARACTERS_KEY).await
}

pub async fn set_excluded_extraction_characters(pool: &Pool, character_ids: &[i64]) -> Result<()> {
    set_excluded_characters(pool, EXCLUDED_EXTRACTION_CHARACTERS_KEY, character_ids).await
}

async fn get_excluded_characters(pool: &Pool, key: &str) -> Result<Vec<i64>> {
    let Some(raw) = get_app_setting(pool, key).await? else {
        return Ok(Vec::new());
    };
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT character_id FROM characters \
         WHERE character_id IN (SELECT CAST(value AS INTEGER) FROM json_each(?))",
    )
    .bind(&raw)
    .fetch_all(pool)
    .await?;
    Ok(existing)
}

async fn set_excluded_characters(pool: &Pool, key: &str, character_ids: &[i64]) -> Result<()> {
    let json = serde_json::to_string(character_ids)?;
    set_app_setting(pool, key, &json).await
}
