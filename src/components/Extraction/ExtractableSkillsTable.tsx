import { useMemo, useState } from 'react';
import { match } from 'ts-pattern';

import { SkillLevelPips } from '@/components/SkillLevelPips';
import { Badge } from '@/components/ui/badge';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { ExtractableReason, type ExtractableSkillRow } from '@/generated/types';
import { formatSkillpoints, toRoman } from '@/lib/utils';
import { useSkillDetailStore } from '@/stores/skillDetailStore';

type Filter = 'all' | 'not_in_plan' | 'above_target' | 'extraction_plan';
type SortKey = 'eligible' | 'name';

interface ExtractableSkillsTableProps {
  rows: ExtractableSkillRow[];
  characterId: number;
  hasExtractionPlan: boolean;
}

function reasonLabel(reason: ExtractableReason) {
  return match(reason)
    .with(ExtractableReason.NotInPlan, () => 'Not in plan')
    .with(ExtractableReason.AboveTarget, () => 'Above target')
    .exhaustive();
}

export function ExtractableSkillsTable({
  rows,
  characterId,
  hasExtractionPlan,
}: ExtractableSkillsTableProps) {
  const [filter, setFilter] = useState<Filter>('all');
  const [sortKey, setSortKey] = useState<SortKey>('eligible');
  const openSkillDetail = useSkillDetailStore((state) => state.openSkillDetail);

  const visibleRows = useMemo(() => {
    const filtered = rows.filter((row) =>
      match(filter)
        .with('all', () => true)
        .with('not_in_plan', () => row.reason === ExtractableReason.NotInPlan)
        .with(
          'above_target',
          () => row.reason === ExtractableReason.AboveTarget
        )
        .with('extraction_plan', () => row.in_extraction_plan)
        .exhaustive()
    );
    return match(sortKey)
      .with('eligible', () => filtered)
      .with('name', () =>
        [...filtered].sort((a, b) => a.name.localeCompare(b.name))
      )
      .exhaustive();
  }, [rows, filter, sortKey]);

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-4">
        <h3 className="text-sm font-semibold">
          Extractable skills ({visibleRows.length})
        </h3>
        <Select value={filter} onValueChange={(v) => setFilter(v as Filter)}>
          <SelectTrigger className="w-48">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="all">All eligible skills</SelectItem>
            <SelectItem value="not_in_plan">Not in plan</SelectItem>
            <SelectItem value="above_target">Above target</SelectItem>
            {hasExtractionPlan && (
              <SelectItem value="extraction_plan">
                In Extraction Plan
              </SelectItem>
            )}
          </SelectContent>
        </Select>
      </div>
      {visibleRows.length === 0 ? (
        <p className="text-sm text-muted-foreground py-6 text-center">
          No skill points to extract here.
        </p>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>
                <button
                  type="button"
                  className="hover:underline"
                  onClick={() => setSortKey('name')}
                >
                  Skill{sortKey === 'name' ? ' ↓' : ''}
                </button>
              </TableHead>
              <TableHead>Current</TableHead>
              <TableHead>Protected</TableHead>
              <TableHead className="text-right">
                <button
                  type="button"
                  className="hover:underline"
                  onClick={() => setSortKey('eligible')}
                >
                  Eligible SP{sortKey === 'eligible' ? ' ↓' : ''}
                </button>
              </TableHead>
              <TableHead>Reason</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {visibleRows.map((row) => (
              <TableRow key={row.skill_type_id}>
                <TableCell>
                  <button
                    type="button"
                    className="font-medium text-left hover:underline focus-visible:underline focus-visible:outline-none"
                    onClick={() =>
                      openSkillDetail(row.skill_type_id, characterId)
                    }
                  >
                    {row.name}
                  </button>
                  <div className="text-xs text-muted-foreground">
                    {row.group_name}
                  </div>
                </TableCell>
                <TableCell>
                  <div className="flex items-center gap-2">
                    <SkillLevelPips trainedLevel={row.trained_level} />
                    <span className="text-xs text-muted-foreground">
                      {formatSkillpoints(row.skillpoints)}
                    </span>
                  </div>
                </TableCell>
                <TableCell>
                  {row.protected_level > 0
                    ? `${toRoman(row.protected_level)} (${formatSkillpoints(row.protected_sp)})`
                    : '—'}
                </TableCell>
                <TableCell className="text-right font-semibold">
                  {formatSkillpoints(row.eligible_sp)}
                </TableCell>
                <TableCell>
                  <div className="flex gap-1">
                    <Badge variant="outline">{reasonLabel(row.reason)}</Badge>
                    {row.in_extraction_plan && (
                      <Badge variant="secondary">Extraction Plan</Badge>
                    )}
                  </div>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </div>
  );
}
