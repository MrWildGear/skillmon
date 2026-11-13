use anyhow::Result;
use tauri_plugin_notification::NotificationExt;

use crate::db;
use crate::extraction;
use crate::notifications::{self, DataType, NotificationChecker, NotificationContext};

pub const NOTIFICATION_TYPE_EXTRACTION_READY: &str = "skill_extraction_ready";

pub struct ExtractionReadyChecker;

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Notify,
    Clear,
    Keep,
}

/// Notifies only when the available count rises, so dismissing a notification
/// while the condition still holds doesn't re-create it on the next refresh.
fn decide(available: i64, last_notified: i64) -> Decision {
    if available == 0 {
        Decision::Clear
    } else if available > last_notified {
        Decision::Notify
    } else {
        Decision::Keep
    }
}

fn message(available: i64) -> String {
    if available == 1 {
        "You have enough eligible skill points for one Skill Extractor.".to_string()
    } else {
        format!(
            "You have enough eligible skill points for {} Skill Extractors.",
            available
        )
    }
}

async fn clear(ctx: &NotificationContext<'_>, character_id: i64) -> Result<()> {
    if db::clear_notification(ctx.pool, character_id, NOTIFICATION_TYPE_EXTRACTION_READY).await? {
        if let Err(e) = notifications::emit_snapshot(ctx.app, ctx.pool).await {
            eprintln!("Failed to emit notifications snapshot: {}", e);
        }
    }
    Ok(())
}

#[async_trait::async_trait]
impl NotificationChecker for ExtractionReadyChecker {
    fn notification_type(&self) -> &'static str {
        NOTIFICATION_TYPE_EXTRACTION_READY
    }

    fn data_triggers(&self) -> &[DataType] {
        &[DataType::Skills]
    }

    async fn check(&self, ctx: &NotificationContext<'_>, character_id: i64) -> Result<()> {
        let Some(setting) = db::get_notification_setting(
            ctx.pool,
            character_id,
            NOTIFICATION_TYPE_EXTRACTION_READY,
        )
        .await?
        else {
            return Ok(());
        };

        if !setting.enabled {
            return clear(ctx, character_id).await;
        }

        let effective =
            db::extraction::get_effective_extraction_settings(ctx.pool, character_id).await?;
        let settings = &effective.own;
        let available = if effective.extraction_plan_id.is_some() {
            extraction::analyze(ctx.pool, character_id)
                .await?
                .extraction_plan
                .map_or(0, |p| p.summary.available_extractions)
        } else {
            0
        };

        match decide(available, settings.last_notified_extractions) {
            Decision::Clear => clear(ctx, character_id).await?,
            Decision::Keep => {}
            Decision::Notify => {
                db::clear_notification(ctx.pool, character_id, NOTIFICATION_TYPE_EXTRACTION_READY)
                    .await?;

                let title = "Skill Extractor Ready";
                let message = message(available);
                db::create_notification(
                    ctx.pool,
                    character_id,
                    NOTIFICATION_TYPE_EXTRACTION_READY,
                    title,
                    &message,
                )
                .await?;

                if let Err(e) = notifications::emit_snapshot(ctx.app, ctx.pool).await {
                    eprintln!("Failed to emit notifications snapshot: {}", e);
                }

                let character_name = db::get_character(ctx.pool, character_id)
                    .await
                    .ok()
                    .flatten()
                    .map(|c| c.character_name)
                    .unwrap_or_else(|| format!("Character {}", character_id));
                if let Err(e) = ctx
                    .app
                    .notification()
                    .builder()
                    .title(format!("{} - {}", character_name, title))
                    .body(&message)
                    .show()
                {
                    eprintln!("Failed to send system notification: {}", e);
                }
            }
        }

        // Tracking the current count (not just the peak) lets a later rise notify again.
        if available != settings.last_notified_extractions {
            db::extraction::set_last_notified_extractions(ctx.pool, character_id, available)
                .await?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notifies_when_first_extraction_becomes_available() {
        assert_eq!(decide(1, 0), Decision::Notify);
    }

    #[test]
    fn does_not_renotify_at_same_count() {
        assert_eq!(decide(1, 1), Decision::Keep);
    }

    #[test]
    fn notifies_again_when_count_rises() {
        assert_eq!(decide(2, 1), Decision::Notify);
    }

    #[test]
    fn keeps_quiet_when_count_drops_but_stays_positive() {
        assert_eq!(decide(1, 2), Decision::Keep);
    }

    #[test]
    fn clears_when_nothing_available() {
        assert_eq!(decide(0, 3), Decision::Clear);
        assert_eq!(decide(0, 0), Decision::Clear);
    }

    #[test]
    fn message_names_the_extractor_count() {
        assert_eq!(
            message(1),
            "You have enough eligible skill points for one Skill Extractor."
        );
        assert_eq!(
            message(3),
            "You have enough eligible skill points for 3 Skill Extractors."
        );
    }
}
