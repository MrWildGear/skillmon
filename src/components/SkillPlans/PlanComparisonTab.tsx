import { useNavigate } from '@tanstack/react-router';
import { useMemo } from 'react';
import { match } from 'ts-pattern';

import { CharacterFilterMenu } from '@/components/CharacterFilterMenu';
import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { useAccountsAndCharacters } from '@/hooks/tauri/useAccountsAndCharacters';
import {
  useExcludedComparisonCharacters,
  usePersistExcludedComparisonCharacters,
} from '@/hooks/tauri/useExcludedComparisonCharacters';
import { usePlanComparisonAll } from '@/hooks/tauri/usePlanComparisonAll';
import { formatDuration, formatNumber } from '@/lib/utils';

interface PlanComparisonTabProps {
  planId: number;
}

export function PlanComparisonTab({ planId }: PlanComparisonTabProps) {
  const { data, isLoading, error } = usePlanComparisonAll(planId);
  const { data: accountsData } = useAccountsAndCharacters();
  const navigate = useNavigate();
  const { data: persistedExcluded } = useExcludedComparisonCharacters();
  const persistExcluded = usePersistExcludedComparisonCharacters();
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

  const filteredComparisons = useMemo(() => {
    const comparisons = data?.comparisons ?? [];
    return comparisons
      .filter((c) => !excludedCharacterIds.has(c.character_id))
      .sort((a, b) => {
        if (b.completed_sp !== a.completed_sp) {
          return b.completed_sp - a.completed_sp;
        }
        return a.character_name.localeCompare(b.character_name);
      });
  }, [data?.comparisons, excludedCharacterIds]);

  if (isLoading) {
    return (
      <div className="flex items-center justify-center p-8">
        <p className="text-muted-foreground">Calculating comparisons...</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center justify-center p-8 text-destructive">
        Error:{' '}
        {error instanceof Error ? error.message : 'Failed to load comparison'}
      </div>
    );
  }

  if (!data || data.comparisons.length === 0) {
    return (
      <div className="flex items-center justify-center p-8 text-muted-foreground">
        No characters found for comparison.
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full space-y-4 p-4">
      <div className="flex justify-between items-center">
        <h3 className="h-section">Character Progress Comparison</h3>
        <CharacterFilterMenu
          characters={data.comparisons}
          excludedCharacterIds={excludedCharacterIds}
          onExcludedChange={persistExcluded}
        />
      </div>

      <div className="border rounded-md flex-1 min-h-0">
        <ScrollArea className="h-full">
          <Table>
            <TableHeader className="sticky top-0 bg-background z-10">
              <TableRow>
                <TableHead className="bg-background border-b">
                  Character
                </TableHead>
                <TableHead className="bg-background border-b">
                  Account
                </TableHead>
                <TableHead className="text-right bg-background border-b">
                  Completed SP
                </TableHead>
                <TableHead className="text-right bg-background border-b">
                  Missing SP
                </TableHead>
                <TableHead className="text-right bg-background border-b">
                  Time Remaining
                </TableHead>
                <TableHead className="bg-background border-b">Status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {filteredComparisons.map((c) => (
                <TableRow
                  key={c.character_id}
                  className="cursor-pointer hover:bg-muted/50"
                  onClick={() =>
                    navigate({
                      to: '/characters/$characterId/plans',
                      params: { characterId: String(c.character_id) },
                      search: { planId },
                    })
                  }
                >
                  <TableCell className="font-medium">
                    {c.character_name}
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {characterAccountMap.get(c.character_id) ?? '—'}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatNumber(c.completed_sp)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatNumber(c.missing_sp)}
                  </TableCell>
                  <TableCell className="text-right">
                    {formatDuration(c.time_to_completion_seconds, {
                      showSeconds: false,
                      zeroLabel: 'Complete',
                      minLabel: '< 1m',
                    })}
                  </TableCell>
                  <TableCell>
                    <div className="flex gap-2">
                      <Badge
                        variant={match(c.status)
                          .with('complete', () => 'default' as const)
                          .with('in_progress', () => 'secondary' as const)
                          .otherwise(() => 'outline' as const)}
                      >
                        {c.status.replace('_', ' ')}
                      </Badge>
                      {!c.has_prerequisites && (
                        <Badge variant="destructive">Missing Prereqs</Badge>
                      )}
                    </div>
                  </TableCell>
                </TableRow>
              ))}
              {filteredComparisons.length === 0 && (
                <TableRow>
                  <TableCell
                    colSpan={6}
                    className="text-center py-8 text-muted-foreground"
                  >
                    No characters selected or available.
                  </TableCell>
                </TableRow>
              )}
            </TableBody>
          </Table>
        </ScrollArea>
      </div>
    </div>
  );
}
