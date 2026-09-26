import { Link } from '@tanstack/react-router';
import { X } from 'lucide-react';
import { toast } from 'sonner';

import { Badge } from '@/components/ui/badge';
import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import type { SkillPlanResponse } from '@/generated/types';
import { useSetSkillPlanParent } from '@/hooks/tauri/useSkillPlans';
import { parentPlanOptions } from '@/lib/planParents';

const NONE = 'none';

interface PlanParentPickerProps {
  planId: number;
  parentPlanId: number | null;
  plans: SkillPlanResponse[];
  childPlans: SkillPlanResponse[];
}

export function PlanParentPicker({
  planId,
  parentPlanId,
  plans,
  childPlans,
}: PlanParentPickerProps) {
  const setParent = useSetSkillPlanParent();

  const assign = (targetPlanId: number, parent: number | null) => {
    setParent.mutate(
      { planId: targetPlanId, parentPlanId: parent },
      {
        onError: (error) =>
          toast.error(error instanceof Error ? error.message : String(error)),
      }
    );
  };

  if (childPlans.length > 0) {
    return (
      <div className="flex flex-wrap items-center gap-1.5 text-sm">
        <span className="text-muted-foreground">Includes</span>
        {childPlans.map((child) => (
          <Badge key={child.plan_id} variant="secondary" className="gap-1">
            <Link
              to="/plans/$planId"
              params={{ planId: String(child.plan_id) }}
              className="hover:underline"
            >
              {child.name}
            </Link>
            <button
              type="button"
              onClick={() => assign(child.plan_id, null)}
              disabled={setParent.isPending}
              title={`Remove ${child.name} from this plan`}
              className="rounded-sm opacity-70 hover:opacity-100"
            >
              <X className="h-3 w-3" />
            </button>
          </Badge>
        ))}
      </div>
    );
  }

  return (
    <div className="flex items-center gap-2 text-sm">
      <Label
        htmlFor={`plan-parent-${planId}`}
        className="text-muted-foreground"
      >
        Parent plan
      </Label>
      <Select
        value={parentPlanId === null ? NONE : String(parentPlanId)}
        onValueChange={(v) => assign(planId, v === NONE ? null : Number(v))}
        disabled={setParent.isPending}
      >
        <SelectTrigger id={`plan-parent-${planId}`} size="sm" className="w-56">
          <SelectValue placeholder="None" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE}>None</SelectItem>
          {parentPlanOptions(plans, planId).map((plan) => (
            <SelectItem key={plan.plan_id} value={String(plan.plan_id)}>
              {plan.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {parentPlanId !== null && (
        <Link
          to="/plans/$planId"
          params={{ planId: String(parentPlanId) }}
          className="text-xs text-muted-foreground underline decoration-dotted underline-offset-4 hover:decoration-solid"
        >
          Open parent
        </Link>
      )}
    </div>
  );
}
