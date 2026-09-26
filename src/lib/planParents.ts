import type { SkillPlanResponse } from '@/generated/types';

export function childPlansOf(
  plans: SkillPlanResponse[],
  planId: number
): SkillPlanResponse[] {
  return plans.filter((plan) => plan.parent_plan_id === planId);
}

/**
 * Plans that `planId` may be assigned to. Nesting is one level deep, so a plan
 * with children cannot become a child, and child plans cannot be parents.
 */
export function parentPlanOptions(
  plans: SkillPlanResponse[],
  planId: number
): SkillPlanResponse[] {
  if (childPlansOf(plans, planId).length > 0) {
    return [];
  }
  return plans.filter(
    (plan) => plan.plan_id !== planId && plan.parent_plan_id == null
  );
}
