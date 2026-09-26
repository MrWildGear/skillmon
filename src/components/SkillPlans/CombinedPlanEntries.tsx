import { Link } from '@tanstack/react-router';

import { SkillLevelPips } from '@/components/SkillLevelPips';
import type { SkillPlanResponse } from '@/generated/types';
import { useEffectivePlanEntries } from '@/hooks/tauri/useSkillPlans';
import { formatNumber, toRoman } from '@/lib/utils';

interface CombinedPlanEntriesProps {
  planId: number;
  childPlans: SkillPlanResponse[];
}

/** Read-only list of the entries this plan inherits from its child plans. */
export function CombinedPlanEntries({
  planId,
  childPlans,
}: CombinedPlanEntriesProps) {
  const { data: entries = [] } = useEffectivePlanEntries(planId);

  return (
    <div className="border-t border-border">
      {childPlans.map((child) => {
        const inherited = entries.filter((e) => e.plan_id === child.plan_id);
        return (
          <section key={child.plan_id}>
            <div className="flex items-center justify-between px-4 py-2 bg-muted/30 text-sm">
              <Link
                to="/plans/$planId"
                params={{ planId: String(child.plan_id) }}
                className="font-medium hover:underline"
              >
                From {child.name}
              </Link>
              <span className="text-muted-foreground">
                {inherited.length === 0
                  ? 'Nothing new'
                  : `${inherited.length} entries`}
              </span>
            </div>
            {inherited.map((entry) => (
              <div
                key={entry.entry_id}
                className="flex items-center gap-3 px-4 py-1.5 border-b border-border text-sm text-muted-foreground"
              >
                <SkillLevelPips queuedLevel={entry.planned_level} />
                <span className="flex-1 truncate">
                  {entry.skill_name} {toRoman(entry.planned_level)}
                </span>
                <span className="tabular-nums">
                  {formatNumber(entry.skillpoints_for_level)} SP
                </span>
              </div>
            ))}
          </section>
        );
      })}
    </div>
  );
}
