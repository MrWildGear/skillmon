import { match, P } from 'ts-pattern';

import { useExtractionAnalysis } from '@/hooks/tauri/useExtraction';

import { ExtractableSkillsTable } from './ExtractableSkillsTable';
import { ExtractionPlanPickers } from './ExtractionPlanPickers';
import { ExtractionPlanProgress } from './ExtractionPlanProgress';
import { ExtractionSummaryCards } from './ExtractionSummaryCards';

function Centered({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-center py-12">
      <p className="text-muted-foreground">{children}</p>
    </div>
  );
}

export function SkillExtraction({ characterId }: { characterId: number }) {
  const {
    data: analysis,
    isLoading,
    error,
  } = useExtractionAnalysis(characterId);

  return (
    <div className="h-full overflow-y-auto bg-card">
      <div className="p-4 space-y-6 max-w-5xl">
        <ExtractionPlanPickers
          characterId={characterId}
          masterPlanId={analysis?.own_master_plan_id ?? null}
          extractionPlanId={analysis?.own_extraction_plan_id ?? null}
        />
        {match({ analysis, isLoading, error })
          .with({ isLoading: true }, () => (
            <Centered>Loading extraction analysis…</Centered>
          ))
          .with({ error: P.not(P.nullish) }, ({ error }) => (
            <Centered>{String(error)}</Centered>
          ))
          .with({ analysis: P.nullish }, () => (
            <Centered>No extraction data for this character yet.</Centered>
          ))
          .with({ analysis: { master_plan_id: P.nullish } }, () => (
            <Centered>
              Choose a Master Skill Plan to see which skill points you can
              extract.
            </Centered>
          ))
          .otherwise(
            ({ analysis: a }) =>
              a && (
                <>
                  <div className="border-y border-border py-4">
                    <ExtractionSummaryCards analysis={a} />
                  </div>
                  {a.extraction_plan && (
                    <div className="border-b border-border pb-4">
                      <ExtractionPlanProgress progress={a.extraction_plan} />
                    </div>
                  )}
                  <ExtractableSkillsTable
                    rows={a.rows}
                    characterId={characterId}
                    hasExtractionPlan={a.extraction_plan != null}
                  />
                </>
              )
          )}
      </div>
    </div>
  );
}
