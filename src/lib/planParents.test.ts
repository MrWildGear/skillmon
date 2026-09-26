import { describe, expect, it } from 'vitest';

import type { SkillPlanResponse } from '@/generated/types';

import { childPlansOf, parentPlanOptions } from './planParents';

function plan(id: number, parent: number | null = null): SkillPlanResponse {
  return {
    plan_id: id,
    name: `Plan ${id}`,
    description: undefined,
    auto_prerequisites: true,
    created_at: 0,
    updated_at: 0,
    group_id: undefined,
    sort_order: 0,
    parent_plan_id: parent ?? undefined,
  };
}

describe('parentPlanOptions', () => {
  const plans = [plan(1), plan(2, 1), plan(3), plan(4)];

  it('excludes the plan itself and plans that are already children', () => {
    expect(parentPlanOptions(plans, 3).map((p) => p.plan_id)).toEqual([1, 4]);
  });

  it('offers nothing for a plan that has children', () => {
    expect(parentPlanOptions(plans, 1)).toEqual([]);
  });

  it('lets a child move to another top-level plan', () => {
    expect(parentPlanOptions(plans, 2).map((p) => p.plan_id)).toEqual([
      1, 3, 4,
    ]);
  });
});

describe('childPlansOf', () => {
  it('returns plans whose parent is the given plan', () => {
    expect(
      childPlansOf([plan(1), plan(2, 1), plan(3, 1)], 1).map((p) => p.plan_id)
    ).toEqual([2, 3]);
  });
});
