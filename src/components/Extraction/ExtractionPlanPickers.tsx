import { Link } from '@tanstack/react-router';

import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import {
  useExtractionDefaults,
  useSetCharacterExtractionPlans,
  useSetExtractionDefaults,
} from '@/hooks/tauri/useExtraction';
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
  /** Plan used when nothing is picked; labels the empty option and backs "Edit plan". */
  fallbackPlanId?: number | null;
}

function PlanPicker({
  id,
  label,
  description,
  value,
  onChange,
  disabled,
  fallbackPlanId = null,
}: PlanPickerProps) {
  const { data: plans = [] } = useSkillPlans();
  const fallbackName = plans.find((p) => p.plan_id === fallbackPlanId)?.name;
  const noneLabel = fallbackName ? `Default (${fallbackName})` : 'No plan';
  const editPlanId = value ?? fallbackPlanId;

  return (
    <div className="space-y-1.5 flex-1 min-w-0">
      <div className="flex items-baseline justify-between gap-2">
        <Label htmlFor={id}>{label}</Label>
        {editPlanId !== null && (
          <Link
            to="/plans/$planId"
            params={{ planId: String(editPlanId) }}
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
          <SelectValue placeholder={noneLabel} />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE}>{noneLabel}</SelectItem>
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
  const { data: defaults } = useExtractionDefaults();

  return (
    <div className="flex gap-4">
      <PlanPicker
        id="master-plan"
        label="Master Skill Plan"
        description="Skills and levels to keep. Their prerequisites are protected too."
        value={masterPlanId}
        fallbackPlanId={defaults?.master_plan_id ?? null}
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
        fallbackPlanId={defaults?.extraction_plan_id ?? null}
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

export function ExtractionDefaultPickers() {
  const { data: defaults } = useExtractionDefaults();
  const setDefaults = useSetExtractionDefaults();
  const masterPlanId = defaults?.master_plan_id ?? null;
  const extractionPlanId = defaults?.extraction_plan_id ?? null;

  return (
    <div className="flex gap-4">
      <PlanPicker
        id="default-master-plan"
        label="Default Master Plan"
        description="Used by every character that hasn't picked its own Master Plan."
        value={masterPlanId}
        onChange={(planId) =>
          setDefaults.mutate({ masterPlanId: planId, extractionPlanId })
        }
        disabled={!defaults || setDefaults.isPending}
      />
      <PlanPicker
        id="default-extraction-plan"
        label="Default Extraction Plan"
        description="Used by every character that hasn't picked its own Extraction Plan."
        value={extractionPlanId}
        onChange={(planId) =>
          setDefaults.mutate({ masterPlanId, extractionPlanId: planId })
        }
        disabled={!defaults || setDefaults.isPending}
      />
    </div>
  );
}
