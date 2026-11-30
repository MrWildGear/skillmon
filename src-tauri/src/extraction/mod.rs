use std::collections::{hash_map::Entry, HashMap, HashSet};

use anyhow::Result;
use serde::Serialize;
use typeshare::typeshare;

use crate::db;
use crate::skill_plans::graph::{PlanDag, PlanNode};
use crate::ts_types::i64_ts;
use crate::utils;

pub mod calc;
pub mod market;

pub use calc::ExtractionSummary;

#[typeshare]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractableReason {
    NotInPlan,
    AboveTarget,
}

#[typeshare]
#[derive(Debug, Clone, Serialize)]
pub struct ExtractableSkillRow {
    pub skill_type_id: i64_ts,
    pub name: String,
    pub group_name: String,
    pub trained_level: i64_ts,
    pub protected_level: i64_ts,
    pub skillpoints: i64_ts,
    pub protected_sp: i64_ts,
    pub eligible_sp: i64_ts,
    pub reason: ExtractableReason,
    pub in_extraction_plan: bool,
}

#[typeshare]
#[derive(Debug, Clone, Serialize)]
pub struct ExtractionPlanProgress {
    pub plan_id: i64_ts,
    /// Covers only SP in skills that appear in the Extraction Plan.
    pub summary: ExtractionSummary,
    pub trained_sp: i64_ts,
    pub target_sp: i64_ts,
    /// Skill Extractors usable once every plan skill reaches its target level.
    pub extractions_at_completion: i64_ts,
}

#[typeshare]
#[derive(Debug, Clone, Serialize)]
pub struct ExtractionAnalysis {
    pub character_id: i64_ts,
    /// Effective plans: the character's own, or the app-wide default when it has none.
    pub master_plan_id: Option<i64_ts>,
    pub extraction_plan_id: Option<i64_ts>,
    /// The character's own choices; `None` means it follows the default.
    pub own_master_plan_id: Option<i64_ts>,
    pub own_extraction_plan_id: Option<i64_ts>,
    /// Trained SP only; unallocated SP is excluded because extractors cannot take it.
    pub total_sp: i64_ts,
    pub unallocated_sp: i64_ts,
    pub is_omega: bool,
    pub rows: Vec<ExtractableSkillRow>,
    pub overall: ExtractionSummary,
    pub extraction_plan: Option<ExtractionPlanProgress>,
}

async fn master_closure(pool: &db::Pool, plan_id: i64) -> Result<HashSet<PlanNode>> {
    let mut dag = PlanDag::new();
    for (skill_type_id, level) in
        db::skill_plans::get_effective_plan_nodes_in_order(pool, plan_id).await?
    {
        dag.add_recursive(
            pool,
            PlanNode {
                skill_type_id,
                level,
            },
        )
        .await?;
    }
    Ok(dag.nodes)
}

async fn plan_target_levels(pool: &db::Pool, plan_id: i64) -> Result<HashMap<i64, i64>> {
    let nodes = db::skill_plans::get_effective_plan_nodes_in_order(pool, plan_id).await?;
    Ok(calc::protected_levels(nodes.into_iter().map(
        |(skill_type_id, level)| PlanNode {
            skill_type_id,
            level,
        },
    )))
}

fn rank_of(ranks: &HashMap<i64, utils::SkillAttributes>, skill_type_id: i64) -> i64 {
    ranks.get(&skill_type_id).and_then(|a| a.rank).unwrap_or(1)
}

pub async fn analyze(pool: &db::Pool, character_id: i64) -> Result<ExtractionAnalysis> {
    let settings = db::extraction::get_effective_extraction_settings(pool, character_id).await?;
    let character = db::get_character(pool, character_id).await?;
    let skills = db::get_character_skills(pool, character_id).await?;

    let protected = match settings.master_plan_id {
        Some(plan_id) => calc::protected_levels(master_closure(pool, plan_id).await?),
        None => HashMap::new(),
    };
    let extraction_targets = match settings.extraction_plan_id {
        Some(plan_id) => Some(plan_target_levels(pool, plan_id).await?),
        None => None,
    };

    let mut skill_ids: Vec<i64> = skills.iter().map(|s| s.skill_id).collect();
    if let Some(targets) = &extraction_targets {
        skill_ids.extend(targets.keys().copied());
    }
    skill_ids.sort_unstable();
    skill_ids.dedup();

    let ranks = utils::get_skill_attributes(pool, &skill_ids)
        .await
        .map_err(anyhow::Error::msg)?;
    let names = db::extraction::get_skill_names_and_groups(pool, &skill_ids).await?;

    let total_sp: i64 = skills.iter().map(|s| s.skillpoints_in_skill).sum();
    let mut rows = Vec::new();
    let mut overall_eligible = 0;
    let mut plan_eligible = 0;

    for skill in &skills {
        let rank = rank_of(&ranks, skill.skill_id);
        let protected_level = protected.get(&skill.skill_id).copied().unwrap_or(0);
        let eligible_sp =
            calc::eligible_for_skill(skill.skillpoints_in_skill, rank, protected_level);
        if eligible_sp == 0 {
            continue;
        }

        let target_level = extraction_targets
            .as_ref()
            .and_then(|t| t.get(&skill.skill_id).copied());
        let in_extraction_plan = target_level.is_some();
        overall_eligible += eligible_sp;
        if let Some(target_level) = target_level {
            plan_eligible += calc::plan_eligible_for_skill(
                skill.skillpoints_in_skill,
                rank,
                protected_level,
                target_level,
            );
        }

        let info = names.get(&skill.skill_id);
        rows.push(ExtractableSkillRow {
            skill_type_id: skill.skill_id,
            name: info
                .map(|i| i.name.clone())
                .unwrap_or_else(|| format!("Skill {}", skill.skill_id)),
            group_name: info.map(|i| i.group_name.clone()).unwrap_or_default(),
            trained_level: skill.trained_skill_level,
            protected_level,
            skillpoints: skill.skillpoints_in_skill,
            protected_sp: calc::protected_sp(rank, protected_level),
            eligible_sp,
            reason: if protected_level == 0 {
                ExtractableReason::NotInPlan
            } else {
                ExtractableReason::AboveTarget
            },
            in_extraction_plan,
        });
    }
    rows.sort_by(|a, b| {
        b.eligible_sp
            .cmp(&a.eligible_sp)
            .then_with(|| a.name.cmp(&b.name))
    });

    let extraction_plan = match (settings.extraction_plan_id, &extraction_targets) {
        (Some(plan_id), Some(targets)) => {
            let sp_by_skill: HashMap<i64, i64> = skills
                .iter()
                .map(|s| (s.skill_id, s.skillpoints_in_skill))
                .collect();
            let (mut trained_sp, mut target_sp, mut completed_eligible) = (0, 0, 0);
            for (&skill_id, &level) in targets {
                let rank = rank_of(&ranks, skill_id);
                let target = utils::calculate_sp_for_level(rank, level as i32);
                let current = sp_by_skill.get(&skill_id).copied().unwrap_or(0);
                target_sp += target;
                trained_sp += current.min(target);
                completed_eligible += calc::plan_eligible_for_skill(
                    target,
                    rank,
                    protected.get(&skill_id).copied().unwrap_or(0),
                    level,
                );
            }
            let completed_total_sp = total_sp + (target_sp - trained_sp);
            Some(ExtractionPlanProgress {
                plan_id,
                summary: calc::summarize(plan_eligible, total_sp),
                trained_sp,
                target_sp,
                extractions_at_completion: calc::summarize(completed_eligible, completed_total_sp)
                    .available_extractions,
            })
        }
        _ => None,
    };

    Ok(ExtractionAnalysis {
        character_id,
        master_plan_id: settings.master_plan_id,
        extraction_plan_id: settings.extraction_plan_id,
        own_master_plan_id: settings.own.master_plan_id,
        own_extraction_plan_id: settings.own.extraction_plan_id,
        total_sp,
        unallocated_sp: character.as_ref().map_or(0, |c| c.unallocated_sp),
        is_omega: character.as_ref().is_none_or(|c| c.is_omega),
        rows,
        overall: calc::summarize(overall_eligible, total_sp),
        extraction_plan,
    })
}

#[typeshare]
#[derive(Debug, Clone, Serialize)]
pub struct CharacterExtractionComparison {
    pub character_id: i64_ts,
    pub character_name: String,
    /// The character's own Master Plan; `None` means nothing is protected.
    pub master_plan_id: Option<i64_ts>,
    /// Trained SP only; unallocated SP is excluded because extractors cannot take it.
    pub total_sp: i64_ts,
    pub is_omega: bool,
    /// Covers only SP in the compared plan's skills, above each character's Master protection.
    pub summary: ExtractionSummary,
}

/// Extraction totals for every character, treating `extraction_plan_id` as each one's
/// Extraction Plan while protecting whatever Master Plan the character has assigned.
pub async fn compare_all_characters(
    pool: &db::Pool,
    extraction_plan_id: i64,
) -> Result<Vec<CharacterExtractionComparison>> {
    let extraction_skills = plan_target_levels(pool, extraction_plan_id).await?;
    let characters = db::get_all_characters(pool).await?;
    // Characters often share a Master Plan, so resolve each closure once.
    let mut protection_by_master: HashMap<i64, HashMap<i64, i64>> = HashMap::new();

    let mut comparisons = Vec::with_capacity(characters.len());
    for character in characters {
        let master_plan_id =
            db::extraction::get_effective_extraction_settings(pool, character.character_id)
                .await?
                .master_plan_id;
        let protected = match master_plan_id {
            Some(plan_id) => {
                if let Entry::Vacant(entry) = protection_by_master.entry(plan_id) {
                    entry.insert(calc::protected_levels(master_closure(pool, plan_id).await?));
                }
                protection_by_master.get(&plan_id)
            }
            None => None,
        };

        let skills = db::get_character_skills(pool, character.character_id).await?;
        let skill_ids: Vec<i64> = skills.iter().map(|s| s.skill_id).collect();
        let ranks = utils::get_skill_attributes(pool, &skill_ids)
            .await
            .map_err(anyhow::Error::msg)?;

        let total_sp: i64 = skills.iter().map(|s| s.skillpoints_in_skill).sum();
        let eligible_sp: i64 = skills
            .iter()
            .filter_map(|s| {
                let target_level = *extraction_skills.get(&s.skill_id)?;
                let protected_level = protected
                    .and_then(|p| p.get(&s.skill_id).copied())
                    .unwrap_or(0);
                Some(calc::plan_eligible_for_skill(
                    s.skillpoints_in_skill,
                    rank_of(&ranks, s.skill_id),
                    protected_level,
                    target_level,
                ))
            })
            .sum();

        comparisons.push(CharacterExtractionComparison {
            character_id: character.character_id,
            character_name: character.character_name,
            master_plan_id,
            total_sp,
            is_omega: character.is_omega,
            summary: calc::summarize(eligible_sp, total_sp),
        });
    }
    Ok(comparisons)
}

#[typeshare]
#[derive(Debug, Clone, Serialize)]
pub struct ExtractionOverviewRow {
    pub character_id: i64_ts,
    pub character_name: String,
    pub extraction_plan_id: i64_ts,
    /// True when the plan comes from the app-wide default rather than the character.
    pub extraction_plan_is_default: bool,
    pub is_omega: bool,
    pub summary: ExtractionSummary,
    pub trained_sp: i64_ts,
    pub target_sp: i64_ts,
    pub extractions_at_completion: i64_ts,
}

/// Extraction Plan progress for every character that has an effective Extraction Plan.
pub async fn overview(pool: &db::Pool) -> Result<Vec<ExtractionOverviewRow>> {
    let mut rows = Vec::new();
    for character in db::get_all_characters(pool).await? {
        let analysis = analyze(pool, character.character_id).await?;
        let Some(plan) = analysis.extraction_plan else {
            continue;
        };
        rows.push(ExtractionOverviewRow {
            character_id: character.character_id,
            character_name: character.character_name,
            extraction_plan_id: plan.plan_id,
            extraction_plan_is_default: analysis.own_extraction_plan_id.is_none(),
            is_omega: character.is_omega,
            summary: plan.summary,
            trained_sp: plan.trained_sp,
            target_sp: plan.target_sp,
            extractions_at_completion: plan.extractions_at_completion,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{fixtures, TestDb};

    const CHARACTER_ID: i64 = 90_000_001;
    // Spaceship Command (rank 1) requires nothing; Caldari Frigate (rank 2) requires Spaceship Command I.
    const SPACESHIP_COMMAND: i64 = 3327;
    const CALDARI_FRIGATE: i64 = 3330;
    const GUNNERY: i64 = 3300;

    async fn seed_character(pool: &db::Pool, skills: &[(i64, i64, i64)]) {
        sqlx::query("INSERT INTO characters (character_id, character_name) VALUES (?, 'Test')")
            .bind(CHARACTER_ID)
            .execute(pool)
            .await
            .unwrap();
        let rows: Vec<(i64, i64, i64, i64)> = skills
            .iter()
            .map(|&(id, level, sp)| (id, level, sp, level))
            .collect();
        db::set_character_skills(pool, CHARACTER_ID, &rows)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn analyze_protects_unlisted_prerequisites_and_scopes_extraction_plan() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        let sc_v = utils::calculate_sp_for_level(1, 5);
        let cf_v = utils::calculate_sp_for_level(2, 5);
        let gun_iv = utils::calculate_sp_for_level(1, 4);
        seed_character(
            pool,
            &[
                (SPACESHIP_COMMAND, 5, sc_v),
                (CALDARI_FRIGATE, 5, cf_v),
                (GUNNERY, 4, gun_iv),
            ],
        )
        .await;
        sqlx::query("UPDATE characters SET unallocated_sp = 900000 WHERE character_id = ?")
            .bind(CHARACTER_ID)
            .execute(pool)
            .await
            .unwrap();

        // Master lists only Caldari Frigate IV; Spaceship Command I is protected as its prerequisite.
        let master = fixtures::create_skill_plan(pool, "Master").await;
        fixtures::add_plan_entry(pool, master, CALDARI_FRIGATE, 4, "Planned").await;
        // Gunnery is in both plans, so Master protection still applies to it.
        fixtures::add_plan_entry(pool, master, GUNNERY, 2, "Planned").await;

        let extraction = fixtures::create_skill_plan(pool, "Extraction").await;
        fixtures::add_plan_entry(pool, extraction, GUNNERY, 5, "Planned").await;

        db::extraction::set_extraction_plans(pool, CHARACTER_ID, Some(master), Some(extraction))
            .await
            .unwrap();

        let analysis = analyze(pool, CHARACTER_ID).await.unwrap();
        let row = |id: i64| {
            analysis
                .rows
                .iter()
                .find(|r| r.skill_type_id == id)
                .unwrap()
        };

        let sc = row(SPACESHIP_COMMAND);
        assert!(sc.protected_level >= 1);
        assert_eq!(sc.reason, ExtractableReason::AboveTarget);
        assert_eq!(
            sc.eligible_sp,
            sc_v - utils::calculate_sp_for_level(1, sc.protected_level as i32)
        );

        let cf = row(CALDARI_FRIGATE);
        assert_eq!(cf.protected_level, 4);
        assert_eq!(cf.eligible_sp, cf_v - utils::calculate_sp_for_level(2, 4));

        let gun = row(GUNNERY);
        let gun_eligible = gun_iv - utils::calculate_sp_for_level(1, 2);
        assert_eq!(gun.eligible_sp, gun_eligible);
        assert!(gun.in_extraction_plan);

        assert_eq!(analysis.total_sp, sc_v + cf_v + gun_iv);
        assert_eq!(analysis.unallocated_sp, 900_000);
        let overall: i64 = analysis.rows.iter().map(|r| r.eligible_sp).sum();
        assert_eq!(analysis.overall.eligible_sp, overall);

        let plan = analysis.extraction_plan.unwrap();
        assert_eq!(plan.summary.eligible_sp, gun_eligible);
        assert_eq!(plan.target_sp, utils::calculate_sp_for_level(1, 5));
        assert_eq!(plan.trained_sp, gun_iv);
    }

    #[tokio::test]
    async fn analyze_protects_skills_from_child_plans_of_master() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        let gun_v = utils::calculate_sp_for_level(1, 5);
        seed_character(pool, &[(GUNNERY, 5, gun_v)]).await;

        let master = fixtures::create_skill_plan(pool, "Master").await;
        let child = fixtures::create_skill_plan(pool, "Child").await;
        fixtures::add_plan_entry(pool, child, GUNNERY, 3, "Planned").await;
        db::extraction::set_extraction_plans(pool, CHARACTER_ID, Some(master), None)
            .await
            .unwrap();

        let gunnery = |analysis: &ExtractionAnalysis| {
            analysis
                .rows
                .iter()
                .find(|r| r.skill_type_id == GUNNERY)
                .unwrap()
                .protected_level
        };

        assert_eq!(gunnery(&analyze(pool, CHARACTER_ID).await.unwrap()), 0);

        db::skill_plans::set_plan_parent(pool, child, Some(master))
            .await
            .unwrap();
        assert_eq!(gunnery(&analyze(pool, CHARACTER_ID).await.unwrap()), 3);

        db::skill_plans::set_plan_parent(pool, child, None)
            .await
            .unwrap();
        assert_eq!(gunnery(&analyze(pool, CHARACTER_ID).await.unwrap()), 0);
    }

    #[tokio::test]
    async fn compare_all_characters_counts_only_compared_plan_above_own_master() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        let cf_v = utils::calculate_sp_for_level(2, 5);
        let gun_v = utils::calculate_sp_for_level(1, 5);
        let sc_v = utils::calculate_sp_for_level(1, 5);
        seed_character(
            pool,
            &[
                (CALDARI_FRIGATE, 5, cf_v),
                (GUNNERY, 5, gun_v),
                (SPACESHIP_COMMAND, 5, sc_v),
            ],
        )
        .await;

        // The character's own Master keeps Gunnery III.
        let master = fixtures::create_skill_plan(pool, "Master").await;
        fixtures::add_plan_entry(pool, master, GUNNERY, 3, "Planned").await;
        db::extraction::set_extraction_plans(pool, CHARACTER_ID, Some(master), None)
            .await
            .unwrap();

        // The compared plan lists Gunnery and Caldari Frigate; Spaceship Command is outside it.
        let compared = fixtures::create_skill_plan(pool, "Farm").await;
        fixtures::add_plan_entry(pool, compared, GUNNERY, 5, "Planned").await;
        fixtures::add_plan_entry(pool, compared, CALDARI_FRIGATE, 5, "Planned").await;

        let comparisons = compare_all_characters(pool, compared).await.unwrap();
        assert_eq!(comparisons.len(), 1);
        let c = &comparisons[0];
        assert_eq!(c.master_plan_id, Some(master));
        assert_eq!(c.total_sp, cf_v + gun_v + sc_v);
        assert_eq!(
            c.summary.eligible_sp,
            (gun_v - utils::calculate_sp_for_level(1, 3)) + cf_v
        );
        // Well under 5.5M trained SP, so the floor blocks every extraction.
        assert_eq!(c.summary.available_extractions, 0);
    }

    #[tokio::test]
    async fn analyze_falls_back_to_defaults_until_character_overrides() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        seed_character(pool, &[(GUNNERY, 5, utils::calculate_sp_for_level(1, 5))]).await;
        let default_master = fixtures::create_skill_plan(pool, "Default Master").await;
        fixtures::add_plan_entry(pool, default_master, GUNNERY, 3, "Planned").await;
        let default_extraction = fixtures::create_skill_plan(pool, "Default Farm").await;
        fixtures::add_plan_entry(pool, default_extraction, GUNNERY, 5, "Planned").await;
        db::extraction::set_extraction_defaults(
            pool,
            db::extraction::ExtractionDefaults {
                master_plan_id: Some(default_master),
                extraction_plan_id: Some(default_extraction),
            },
        )
        .await
        .unwrap();

        let analysis = analyze(pool, CHARACTER_ID).await.unwrap();
        assert_eq!(analysis.master_plan_id, Some(default_master));
        assert_eq!(analysis.extraction_plan_id, Some(default_extraction));
        assert_eq!(analysis.own_master_plan_id, None);
        assert_eq!(analysis.rows[0].protected_level, 3);

        let own_master = fixtures::create_skill_plan(pool, "Own Master").await;
        fixtures::add_plan_entry(pool, own_master, GUNNERY, 4, "Planned").await;
        db::extraction::set_extraction_plans(pool, CHARACTER_ID, Some(own_master), None)
            .await
            .unwrap();

        let analysis = analyze(pool, CHARACTER_ID).await.unwrap();
        assert_eq!(analysis.master_plan_id, Some(own_master));
        assert_eq!(analysis.extraction_plan_id, Some(default_extraction));
        assert_eq!(analysis.rows[0].protected_level, 4);

        db::skill_plans::delete_skill_plan(pool, default_extraction)
            .await
            .unwrap();
        let analysis = analyze(pool, CHARACTER_ID).await.unwrap();
        assert_eq!(analysis.extraction_plan_id, None);
        assert!(analysis.extraction_plan.is_none());
    }

    #[tokio::test]
    async fn extractions_at_completion_counts_untrained_plan_skills_at_target() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        // Enough trained SP outside the plan that the 5.5M floor isn't the limit.
        seed_character(pool, &[(SPACESHIP_COMMAND, 5, 6_000_000)]).await;
        let farm = fixtures::create_skill_plan(pool, "Farm").await;
        fixtures::add_plan_entry(pool, farm, CALDARI_FRIGATE, 5, "Planned").await;
        db::extraction::set_extraction_plans(pool, CHARACTER_ID, None, Some(farm))
            .await
            .unwrap();

        let plan = analyze(pool, CHARACTER_ID)
            .await
            .unwrap()
            .extraction_plan
            .unwrap();
        assert_eq!(plan.summary.available_extractions, 0);
        // Caldari Frigate V (rank 2) is 512k SP: one full extraction once trained.
        assert_eq!(plan.extractions_at_completion, 1);
    }

    #[tokio::test]
    async fn extraction_plan_ignores_sp_above_a_prerequisite_target_level() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        // Spaceship Command V is 256k, but the plan only needs level I (as Caldari Frigate's prerequisite).
        seed_character(
            pool,
            &[
                (SPACESHIP_COMMAND, 5, utils::calculate_sp_for_level(1, 5)),
                (GUNNERY, 5, 6_000_000),
            ],
        )
        .await;
        let farm = fixtures::create_skill_plan(pool, "Farm").await;
        fixtures::add_plan_entry(pool, farm, SPACESHIP_COMMAND, 1, "Prerequisite").await;
        fixtures::add_plan_entry(pool, farm, CALDARI_FRIGATE, 5, "Planned").await;
        db::extraction::set_extraction_plans(pool, CHARACTER_ID, None, Some(farm))
            .await
            .unwrap();

        let plan = analyze(pool, CHARACTER_ID)
            .await
            .unwrap()
            .extraction_plan
            .unwrap();
        assert_eq!(
            plan.summary.eligible_sp,
            utils::calculate_sp_for_level(1, 1)
        );
        assert_eq!(plan.summary.available_extractions, 0);
        // Caldari Frigate V (512k) + Spaceship Command I: still one extractor, not more.
        assert_eq!(plan.extractions_at_completion, 1);

        let compared = compare_all_characters(pool, farm).await.unwrap();
        assert_eq!(compared[0].summary.eligible_sp, plan.summary.eligible_sp);
    }

    #[tokio::test]
    async fn overview_lists_only_characters_with_an_effective_extraction_plan() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;

        seed_character(pool, &[(GUNNERY, 4, utils::calculate_sp_for_level(1, 4))]).await;
        assert!(overview(pool).await.unwrap().is_empty());

        let farm = fixtures::create_skill_plan(pool, "Farm").await;
        fixtures::add_plan_entry(pool, farm, GUNNERY, 5, "Planned").await;
        db::extraction::set_extraction_defaults(
            pool,
            db::extraction::ExtractionDefaults {
                master_plan_id: None,
                extraction_plan_id: Some(farm),
            },
        )
        .await
        .unwrap();

        let rows = overview(pool).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].extraction_plan_id, farm);
        assert!(rows[0].extraction_plan_is_default);
        assert_eq!(rows[0].target_sp, utils::calculate_sp_for_level(1, 5));
        assert_eq!(rows[0].trained_sp, utils::calculate_sp_for_level(1, 4));

        db::extraction::set_extraction_plans(pool, CHARACTER_ID, None, Some(farm))
            .await
            .unwrap();
        assert!(!overview(pool).await.unwrap()[0].extraction_plan_is_default);
    }
}
