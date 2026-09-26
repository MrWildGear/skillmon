import { Link } from '@tanstack/react-router';

import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { useSetCharacterExtractionPlans } from '@/hooks/tauri/useExtraction';
import { useSkillPlans } from '@/hooks/tauri/useSkillPlans';

const NONE = 'none';

interface ExtractionPlanPickersProps {
  characterId: number;
  masterPlanId: number | null;
  extractionPlanId: number | null;
}

interface PlanPickerProps {
  id: string;
  label: string;
  description: string;
  value: number | null;
  onChange: (planId: number | null) => void;
  disabled: boolean;
}

function PlanPicker({
  id,
  label,
  description,
  value,
  onChange,
  disabled,
}: PlanPickerProps) {
  const { data: plans = [] } = useSkillPlans();

  return (
    <div className="space-y-1.5 flex-1 min-w-0">
      <div className="flex items-baseline justify-between gap-2">
        <Label htmlFor={id}>{label}</Label>
        {value !== null && (
          <Link
            to="/plans/$planId"
            params={{ planId: String(value) }}
            className="text-xs text-muted-foreground underline decoration-dotted underline-offset-4 hover:decoration-solid"
          >
            Edit plan
          </Link>
        )}
      </div>
      <Select
        value={value === null ? NONE : String(value)}
        onValueChange={(v) => onChange(v === NONE ? null : Number(v))}
        disabled={disabled}
      >
        <SelectTrigger id={id} className="w-full">
          <SelectValue placeholder="No plan" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE}>No plan</SelectItem>
          {plans.map((plan) => (
            <SelectItem key={plan.plan_id} value={String(plan.plan_id)}>
              {plan.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <p className="text-xs text-muted-foreground">{description}</p>
    </div>
  );
}

export function ExtractionPlanPickers({
  characterId,
  masterPlanId,
  extractionPlanId,
}: ExtractionPlanPickersProps) {
  const setPlans = useSetCharacterExtractionPlans();

  return (
    <div className="flex gap-4">
      <PlanPicker
        id="master-plan"
        label="Master Skill Plan"
        description="Skills and levels to keep. Their prerequisites are protected too."
        value={masterPlanId}
        onChange={(planId) =>
          setPlans.mutate({
            characterId,
            masterPlanId: planId,
            extractionPlanId,
          })
        }
        disabled={setPlans.isPending}
      />
      <PlanPicker
        id="extraction-plan"
        label="Extraction Plan"
        description="Skills trained to extract. Drives the Skill Extractor notification."
        value={extractionPlanId}
        onChange={(planId) =>
          setPlans.mutate({
            characterId,
            masterPlanId,
            extractionPlanId: planId,
          })
        }
        disabled={setPlans.isPending}
      />
    </div>
  );
}
