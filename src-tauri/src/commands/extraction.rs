use tauri::{AppHandle, State};

use crate::db;
use crate::esi;
use crate::extraction::{self, CharacterExtractionComparison, ExtractionAnalysis};
use crate::notifications::{self, checkers::ExtractionReadyChecker, NotificationChecker};
use crate::ts_types::i64_ts;

#[tauri::command]
pub async fn get_extraction_analysis(
    pool: State<'_, db::Pool>,
    character_id: i64,
) -> Result<ExtractionAnalysis, String> {
    extraction::analyze(&pool, character_id)
        .await
        .map_err(|e| format!("Failed to analyse skill extraction: {}", e))
}

#[tauri::command]
pub async fn set_character_extraction_plans(
    app: AppHandle,
    pool: State<'_, db::Pool>,
    rate_limits: State<'_, esi::RateLimitStore>,
    character_id: i64,
    master_plan_id: Option<i64>,
    extraction_plan_id: Option<i64>,
) -> Result<(), String> {
    db::extraction::set_extraction_plans(&pool, character_id, master_plan_id, extraction_plan_id)
        .await
        .map_err(|e| format!("Failed to save extraction plans: {}", e))?;

    // Re-check now so the notification reflects the new plans without waiting for the next refresh.
    let ctx = notifications::NotificationContext {
        app: &app,
        pool: &pool,
        rate_limits: &rate_limits,
    };
    if let Err(e) = ExtractionReadyChecker.check(&ctx, character_id).await {
        eprintln!(
            "Extraction notification check failed for character {}: {}",
            character_id, e
        );
    }

    Ok(())
}

#[tauri::command]
pub async fn compare_extraction_with_all_characters(
    pool: State<'_, db::Pool>,
    plan_id: i64,
) -> Result<Vec<CharacterExtractionComparison>, String> {
    extraction::compare_all_characters(&pool, plan_id)
        .await
        .map_err(|e| format!("Failed to compare skill extraction: {}", e))
}

#[tauri::command]
pub async fn get_excluded_extraction_characters(
    pool: State<'_, db::Pool>,
) -> Result<Vec<i64_ts>, String> {
    db::get_excluded_extraction_characters(&pool)
        .await
        .map_err(|e| format!("Failed to get excluded extraction characters: {}", e))
}

#[tauri::command]
pub async fn set_excluded_extraction_characters(
    pool: State<'_, db::Pool>,
    character_ids: Vec<i64_ts>,
) -> Result<(), String> {
    db::set_excluded_extraction_characters(&pool, &character_ids)
        .await
        .map_err(|e| format!("Failed to set excluded extraction characters: {}", e))
}
