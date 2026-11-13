use std::collections::HashMap;

use serde::Serialize;
use typeshare::typeshare;

use crate::skill_plans::graph::PlanNode;
use crate::ts_types::i64_ts;
use crate::utils;

/// SP removed by one Skill Extractor.
pub const EXTRACT_SP: i64 = 500_000;
/// A Skill Extractor can only be used while total SP is at least this much.
pub const MIN_TOTAL_SP: i64 = 5_500_000;

#[typeshare]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ExtractionSummary {
    pub eligible_sp: i64_ts,
    /// Complete extractions possible now, limited by both eligible SP and the total-SP floor.
    pub available_extractions: i64_ts,
    /// Eligible SP short of another full 500k extraction.
    pub leftover_sp: i64_ts,
    /// Most extractions the total-SP floor allows, ignoring eligibility.
    pub floor_cap: i64_ts,
    /// Eligible SP in full 500k chunks that the total-SP floor prevents extracting.
    pub blocked_by_floor_sp: i64_ts,
    /// SP still to train before one more extraction is possible.
    pub sp_to_next_extraction: i64_ts,
}

/// Highest protected level per skill across a plan's prerequisite closure.
pub fn protected_levels(closure: impl IntoIterator<Item = PlanNode>) -> HashMap<i64, i64> {
    let mut levels: HashMap<i64, i64> = HashMap::new();
    for node in closure {
        let level = levels.entry(node.skill_type_id).or_insert(0);
        *level = (*level).max(node.level);
    }
    levels
}

pub fn protected_sp(rank: i64, protected_level: i64) -> i64 {
    utils::calculate_sp_for_level(rank, protected_level as i32)
}

pub fn eligible_for_skill(skillpoints: i64, rank: i64, protected_level: i64) -> i64 {
    (skillpoints - protected_sp(rank, protected_level)).max(0)
}

/// Eligible SP an Extraction Plan accounts for: SP past the plan's target level was
/// not trained by the plan, so it is excluded (e.g. Science V when the plan needs Science I).
pub fn plan_eligible_for_skill(
    skillpoints: i64,
    rank: i64,
    protected_level: i64,
    target_level: i64,
) -> i64 {
    let target_sp = utils::calculate_sp_for_level(rank, target_level as i32);
    eligible_for_skill(skillpoints.min(target_sp), rank, protected_level)
}

/// `total_sp` is the character's trained SP; unallocated SP is never extractable.
pub fn summarize(eligible_sp: i64, total_sp: i64) -> ExtractionSummary {
    let eligible_sp = eligible_sp.max(0);
    // The k-th extraction needs total SP >= MIN_TOTAL_SP + (k - 1) * EXTRACT_SP before it runs.
    let floor_base = MIN_TOTAL_SP - EXTRACT_SP;
    let floor_cap = ((total_sp - floor_base) / EXTRACT_SP).max(0);
    let full = eligible_sp / EXTRACT_SP;
    let available_extractions = full.min(floor_cap);
    let leftover_sp = eligible_sp % EXTRACT_SP;
    let blocked_by_floor_sp = (full - available_extractions) * EXTRACT_SP;

    let next = available_extractions + 1;
    let sp_to_next_extraction = (next * EXTRACT_SP - eligible_sp)
        .max(floor_base + next * EXTRACT_SP - total_sp)
        .max(0);

    ExtractionSummary {
        eligible_sp,
        available_extractions,
        leftover_sp,
        floor_cap,
        blocked_by_floor_sp,
        sp_to_next_extraction,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(skill_type_id: i64, level: i64) -> PlanNode {
        PlanNode {
            skill_type_id,
            level,
        }
    }

    #[test]
    fn protected_levels_takes_highest_level_per_skill() {
        let levels = protected_levels([node(1, 1), node(1, 2), node(1, 4), node(2, 3)]);
        assert_eq!(levels.get(&1), Some(&4));
        assert_eq!(levels.get(&2), Some(&3));
        assert_eq!(levels.get(&3), None);
    }

    #[test]
    fn unplanned_skill_is_fully_eligible() {
        let sp = utils::calculate_sp_for_level(3, 5);
        assert_eq!(eligible_for_skill(sp, 3, 0), sp);
    }

    #[test]
    fn level_five_with_level_four_target_frees_only_level_five() {
        let rank = 2;
        let sp_v = utils::calculate_sp_for_level(rank, 5);
        let sp_iv = utils::calculate_sp_for_level(rank, 4);
        assert_eq!(eligible_for_skill(sp_v, rank, 4), sp_v - sp_iv);
    }

    #[test]
    fn partial_progress_past_protected_level_is_eligible() {
        let rank = 1;
        let sp_iii = utils::calculate_sp_for_level(rank, 3);
        assert_eq!(eligible_for_skill(sp_iii + 1_234, rank, 3), 1_234);
    }

    #[test]
    fn skill_below_protected_level_has_nothing_eligible() {
        let rank = 1;
        let sp_ii = utils::calculate_sp_for_level(rank, 2);
        assert_eq!(eligible_for_skill(sp_ii, rank, 4), 0);
    }

    #[test]
    fn below_floor_allows_no_extractions() {
        let s = summarize(2_000_000, 5_400_000);
        assert_eq!(s.floor_cap, 0);
        assert_eq!(s.available_extractions, 0);
        assert_eq!(s.blocked_by_floor_sp, 2_000_000);
        assert_eq!(s.sp_to_next_extraction, 100_000);
    }

    #[test]
    fn exactly_at_floor_allows_one_extraction() {
        let s = summarize(1_200_000, 5_500_000);
        assert_eq!(s.floor_cap, 1);
        assert_eq!(s.available_extractions, 1);
        assert_eq!(s.leftover_sp, 200_000);
        assert_eq!(s.blocked_by_floor_sp, 500_000);
        assert_eq!(s.sp_to_next_extraction, 500_000);
    }

    #[test]
    fn eligible_sp_limits_when_well_above_floor() {
        let s = summarize(1_300_000, 6_200_000);
        assert_eq!(s.floor_cap, 2);
        assert_eq!(s.available_extractions, 2);
        assert_eq!(s.leftover_sp, 300_000);
        assert_eq!(s.blocked_by_floor_sp, 0);
        assert_eq!(s.sp_to_next_extraction, 300_000);
    }

    #[test]
    fn plan_eligible_ignores_sp_beyond_plan_target() {
        let rank = 1;
        let sp_v = utils::calculate_sp_for_level(rank, 5);
        let sp_i = utils::calculate_sp_for_level(rank, 1);
        assert_eq!(plan_eligible_for_skill(sp_v, rank, 0, 1), sp_i);
        assert_eq!(plan_eligible_for_skill(sp_v, rank, 1, 1), 0);
        assert_eq!(plan_eligible_for_skill(sp_i / 2, rank, 0, 5), sp_i / 2);
    }

    #[test]
    fn extraction_counts_only_once_a_full_500k_is_eligible() {
        let below = summarize(EXTRACT_SP - 1, 10_000_000);
        assert_eq!(below.available_extractions, 0);
        assert_eq!(below.sp_to_next_extraction, 1);

        let exact = summarize(EXTRACT_SP, 10_000_000);
        assert_eq!(exact.available_extractions, 1);

        let just_past = summarize(2 * EXTRACT_SP - 1, 10_000_000);
        assert_eq!(just_past.available_extractions, 1);
        assert_eq!(just_past.leftover_sp, EXTRACT_SP - 1);
    }

    #[test]
    fn small_character_has_no_floor_capacity() {
        let s = summarize(700_000, 1_000_000);
        assert_eq!(s.floor_cap, 0);
        assert_eq!(s.available_extractions, 0);
        assert_eq!(s.sp_to_next_extraction, 4_500_000);
    }
}
