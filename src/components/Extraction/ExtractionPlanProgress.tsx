import type { ExtractionPlanProgress as Progress } from '@/generated/types';
import { formatNumber, formatSkillpoints } from '@/lib/utils';

export const EXTRACT_SP = 500_000;

export function Bar({ percent }: { percent: number }) {
  return (
    <div className="h-2 w-full overflow-hidden rounded-full bg-primary/20">
      <div
        className="h-full bg-primary transition-all"
        style={{ width: `${Math.min(100, Math.max(0, percent))}%` }}
      />
    </div>
  );
}

export function ExtractionPlanProgress({ progress }: { progress: Progress }) {
  const { summary } = progress;
  const towardNext =
    ((EXTRACT_SP - summary.sp_to_next_extraction) / EXTRACT_SP) * 100;
  const completion =
    progress.target_sp > 0
      ? (progress.trained_sp / progress.target_sp) * 100
      : 100;

  return (
    <div className="space-y-3">
      <div className="flex items-baseline justify-between">
        <h3 className="text-sm font-semibold">Extraction Plan</h3>
        <span className="text-sm">
          <span className="text-muted-foreground">Ready now: </span>
          <span className="font-semibold text-status-training">
            {formatNumber(summary.available_extractions)} Skill Extractor
            {summary.available_extractions === 1 ? '' : 's'}
          </span>
          <span className="text-muted-foreground">
            {' '}
            of {formatNumber(progress.extractions_at_completion)} for the full
            plan
          </span>
        </span>
      </div>
      <div className="space-y-1">
        <div className="flex justify-between text-xs text-muted-foreground">
          <span>Toward next extraction</span>
          <span>{formatSkillpoints(summary.sp_to_next_extraction)} to go</span>
        </div>
        <Bar percent={towardNext} />
      </div>
      <div className="space-y-1">
        <div className="flex justify-between text-xs text-muted-foreground">
          <span>Plan trained</span>
          <span>
            {formatSkillpoints(progress.trained_sp)} /{' '}
            {formatSkillpoints(progress.target_sp)}
          </span>
        </div>
        <Bar percent={completion} />
      </div>
      <p className="text-xs text-muted-foreground">
        Eligible SP in Extraction Plan skills:{' '}
        {formatSkillpoints(summary.eligible_sp)}
      </p>
    </div>
  );
}
