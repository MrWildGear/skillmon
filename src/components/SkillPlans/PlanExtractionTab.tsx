import { useNavigate } from '@tanstack/react-router';
import { useMemo } from 'react';

import { CharacterFilterMenu } from '@/components/CharacterFilterMenu';
import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import {
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { useAccountsAndCharacters } from '@/hooks/tauri/useAccountsAndCharacters';
import {
  EXTRACTION_SCOPE,
  useExcludedComparisonCharacters,
  usePersistExcludedComparisonCharacters,
} from '@/hooks/tauri/useExcludedComparisonCharacters';
import { useExtractionComparisonAll } from '@/hooks/tauri/useExtraction';
import { formatNumber, formatSkillpoints } from '@/lib/utils';

interface PlanExtractionTabProps {
  planId: number;
}

const HEAD = 'bg-background border-b';

export function PlanExtractionTab({ planId }: PlanExtractionTabProps) {
  const { data, isLoading, error } = useExtractionComparisonAll(planId);
  const { data: accountsData } = useAccountsAndCharacters();
  const navigate = useNavigate();
  const { data: persistedExcluded } =
    useExcludedComparisonCharacters(EXTRACTION_SCOPE);
  const persistExcluded = usePersistExcludedComparisonCharacters(
    250,
    EXTRACTION_SCOPE
  );
  const excludedCharacterIds = useMemo<Set<number>>(
    () => new Set(persistedExcluded ?? []),
    [persistedExcluded]
  );

  const characterAccountMap = useMemo(() => {
    const map = new Map<number, string>();
    if (!accountsData) return map;
    for (const account of accountsData.accounts) {
      for (const char of account.characters) {
        map.set(char.character_id, account.name);
      }
    }
    return map;
  }, [accountsData]);

  const visible = useMemo(
    () =>
      (data ?? [])
        .filter((c) => !excludedCharacterIds.has(c.character_id))
        .sort(
          (a, b) =>
            b.summary.available_extractions - a.summary.available_extractions ||
            b.summary.eligible_sp - a.summary.eligible_sp ||
            a.character_name.localeCompare(b.character_name)
        ),
    [data, excludedCharacterIds]
  );

  const totals = useMemo(
    () =>
      visible.reduce(
        (acc, c) => ({
          eligible: acc.eligible + c.summary.eligible_sp,
          extractors: acc.extractors + c.summary.available_extractions,
          leftover: acc.leftover + c.summary.leftover_sp,
          blocked: acc.blocked + c.summary.blocked_by_floor_sp,
        }),
        { eligible: 0, extractors: 0, leftover: 0, blocked: 0 }
      ),
    [visible]
  );

  if (isLoading) {
    return (
      <div className="flex items-center justify-center p-8">
        <p className="text-muted-foreground">Calculating extraction...</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center justify-center p-8 text-destructive">
        Error: {error instanceof Error ? error.message : String(error)}
      </div>
    );
  }

  if (!data || data.length === 0) {
    return (
      <div className="flex items-center justify-center p-8 text-muted-foreground">
        No characters found for comparison.
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full space-y-4 p-4">
      <div className="flex justify-between items-start gap-4">
        <div>
          <h3 className="h-section">Extraction Comparison</h3>
          <p className="text-sm text-muted-foreground">
            Treats this plan as every character&apos;s Extraction Plan: only SP
            in this plan&apos;s skills counts, above whatever each
            character&apos;s own Master Skill Plan keeps.
          </p>
        </div>
        <CharacterFilterMenu
          characters={data}
          excludedCharacterIds={excludedCharacterIds}
          onExcludedChange={persistExcluded}
        />
      </div>

      <div className="border rounded-md flex-1 min-h-0">
        <ScrollArea className="h-full">
          <Table>
            <TableHeader className="sticky top-0 bg-background z-10">
              <TableRow>
                <TableHead className={HEAD}>Character</TableHead>
                <TableHead className={HEAD}>Account</TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  Trained SP
                </TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  Eligible SP
                </TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  Extractors Needed
                </TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  Leftover SP
                </TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  Blocked by 5.5M Floor
                </TableHead>
                <TableHead className={`text-right ${HEAD}`}>
                  SP to Next
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {visible.map((c) => (
                <TableRow
                  key={c.character_id}
                  className="cursor-pointer hover:bg-muted/50"
                  onClick={() =>
                    navigate({
                      to: '/characters/$characterId/extraction',
                      params: { characterId: String(c.character_id) },
                    })
                  }
                >
                  <TableCell className="font-medium">
                    <div className="flex items-center gap-2">
                      {c.character_name}
                      {!c.is_omega && <Badge variant="outline">Alpha</Badge>}
                      {c.master_plan_id == null && (
                        <Badge
                          variant="secondary"
                          title="Nothing is protected for this character. Assign a Master Skill Plan in its Extraction tab."
                        >
                          No Master Plan
                        </Badge>
                      )}
                    </div>
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {characterAccountMap.get(c.character_id) ?? '—'}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatSkillpoints(c.total_sp)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatSkillpoints(c.summary.eligible_sp)}
                  </TableCell>
                  <TableCell className="text-right font-semibold">
                    {formatNumber(c.summary.available_extractions)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatSkillpoints(c.summary.leftover_sp)}
                  </TableCell>
                  <TableCell className="text-right text-muted-foreground">
                    {c.summary.blocked_by_floor_sp > 0
                      ? formatSkillpoints(c.summary.blocked_by_floor_sp)
                      : '—'}
                  </TableCell>
                  <TableCell className="text-right text-muted-foreground">
                    {formatSkillpoints(c.summary.sp_to_next_extraction)}
                  </TableCell>
                </TableRow>
              ))}
              {visible.length === 0 && (
                <TableRow>
                  <TableCell
                    colSpan={8}
                    className="text-center py-8 text-muted-foreground"
                  >
                    No characters selected or available.
                  </TableCell>
                </TableRow>
              )}
            </TableBody>
            {visible.length > 0 && (
              <TableFooter>
                <TableRow className="font-semibold">
                  <TableCell colSpan={3}>
                    Total ({visible.length} character
                    {visible.length === 1 ? '' : 's'})
                  </TableCell>
                  <TableCell className="text-right">
                    {formatSkillpoints(totals.eligible)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatNumber(totals.extractors)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatSkillpoints(totals.leftover)}
                  </TableCell>
                  <TableCell className="text-right">
                    {totals.blocked > 0
                      ? formatSkillpoints(totals.blocked)
                      : '—'}
                  </TableCell>
                  <TableCell />
                </TableRow>
              </TableFooter>
            )}
          </Table>
        </ScrollArea>
      </div>
    </div>
  );
}
