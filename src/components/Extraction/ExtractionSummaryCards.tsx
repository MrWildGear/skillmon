import type { ExtractionAnalysis } from '@/generated/types';
import { cn, formatNumber, formatSkillpoints } from '@/lib/utils';

interface StatProps {
  label: string;
  value: string;
  className?: string;
}

function Stat({ label, value, className }: StatProps) {
  return (
    <div className="space-y-1">
      <div className="text-xs text-muted-foreground">{label}</div>
      <div className={cn('text-lg font-semibold', className)}>{value}</div>
    </div>
  );
}

export function ExtractionSummaryCards({
  analysis,
}: {
  analysis: ExtractionAnalysis;
}) {
  const { overall } = analysis;

  return (
    <div className="space-y-3">
      <div className="grid grid-cols-5 gap-4">
        <Stat label="Trained SP" value={formatSkillpoints(analysis.total_sp)} />
        <Stat
          label="Eligible SP"
          value={formatSkillpoints(overall.eligible_sp)}
          className="text-status-paused"
        />
        <Stat
          label="Full Extractions"
          value={formatNumber(overall.available_extractions)}
          className="text-status-training"
        />
        <Stat
          label="Leftover Eligible SP"
          value={formatSkillpoints(overall.leftover_sp)}
        />
        <Stat
          label="Skill Extractors Needed"
          value={formatNumber(overall.available_extractions)}
        />
      </div>
      <div className="space-y-1 text-xs text-muted-foreground">
        {overall.blocked_by_floor_sp > 0 && (
          <p>
            {formatSkillpoints(overall.blocked_by_floor_sp)} of eligible SP
            can&apos;t be extracted yet: a Skill Extractor needs at least 5.5M
            total SP, so trained SP can&apos;t drop below 5M.
          </p>
        )}
        {analysis.unallocated_sp > 0 && (
          <p>
            {formatSkillpoints(analysis.unallocated_sp)} unallocated SP is not
            extractable. Allocate it to a skill first.
          </p>
        )}
        {!analysis.is_omega && (
          <p>
            This character looks like an Alpha clone. Check that it can use a
            Skill Extractor before relying on these numbers.
          </p>
        )}
        <p>
          In game, a skill&apos;s dependents must be extracted before the skill
          itself. The order changes but these totals don&apos;t.
        </p>
      </div>
    </div>
  );
}
