import { Link } from '@tanstack/react-router';
import { useState } from 'react';

import { CharacterPortrait } from '@/components/Accounts/CharacterPortrait';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import {
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import type {
  ExtractionOverviewRow,
  OverviewRow,
  SkillQueueItem,
} from '@/generated/types';
import { useAccountsAndCharacters } from '@/hooks/tauri/useAccountsAndCharacters';
import {
  useExtractionMarketPrices,
  useExtractionOverview,
} from '@/hooks/tauri/useExtraction';
import { useSkillPlans } from '@/hooks/tauri/useSkillPlans';
import {
  type InjectorPriceBasis,
  profitPerExtraction,
} from '@/lib/extractionMarket';
import {
  cn,
  formatDurationFromHours,
  formatNumber,
  formatSkillpoints,
} from '@/lib/utils';
import { useEsiStore } from '@/stores/esiStore';

import { ExtractionMarketSummary, IskValue } from './ExtractionMarketSummary';
import { Bar, EXTRACT_SP } from './ExtractionPlanProgress';

const COLUMNS = [
  'Character',
  'Account',
  'Extraction Plan',
  'Toward Next Extraction',
  'Ready Now / Plan Total',
  'Est. Profit (Ready / Plan)',
  'SP Till End of Plan',
];

function Eta({ sp, training }: { sp: number; training?: OverviewRow }) {
  if (sp <= 0) return null;
  if (!training || training.spPerHour <= 0) {
    return <span className="text-muted-foreground">Not training</span>;
  }
  return <span>~{formatDurationFromHours(sp / training.spPerHour)}</span>;
}

function ReadyOfTotal({ ready, total }: { ready: number; total: number }) {
  return (
    <span title="Skill Extractors usable now / once the whole Extraction Plan is trained">
      <span
        className={cn(
          'font-semibold',
          ready > 0 ? 'text-status-training' : 'text-muted-foreground'
        )}
      >
        {formatNumber(ready)}
      </span>
      <span className="text-muted-foreground"> / {formatNumber(total)}</span>
    </span>
  );
}

function ProfitOfTotal({
  ready,
  total,
  profit,
}: {
  ready: number;
  total: number;
  profit: number | null;
}) {
  if (profit == null) {
    return <span className="text-muted-foreground">—</span>;
  }
  return (
    <div
      className="flex flex-col text-sm"
      title="Injector value minus extractor cost, for extractors usable now / once the whole Extraction Plan is trained"
    >
      <IskValue isk={ready * profit} signed className="font-semibold" />
      <span className="text-xs text-muted-foreground">
        / <IskValue isk={total * profit} />
      </span>
    </div>
  );
}

function TotalsRow({
  rows,
  profit,
}: {
  rows: ExtractionOverviewRow[];
  profit: number | null;
}) {
  const ready = rows.reduce((n, r) => n + r.summary.available_extractions, 0);
  const total = rows.reduce((n, r) => n + r.extractions_at_completion, 0);
  return (
    <TableFooter>
      <TableRow>
        <TableCell colSpan={4} className="font-medium">
          Total Skill Extractors
        </TableCell>
        <TableCell className="tabular-nums">
          <ReadyOfTotal ready={ready} total={total} />
        </TableCell>
        <TableCell>
          <ProfitOfTotal ready={ready} total={total} profit={profit} />
        </TableCell>
        <TableCell />
      </TableRow>
    </TableFooter>
  );
}

interface RowProps {
  row: ExtractionOverviewRow;
  accountName?: string;
  planName?: string;
  training?: OverviewRow;
  profit: number | null;
}

function ExtractionOverviewTableRow({
  row,
  accountName,
  planName,
  training,
  profit,
}: RowProps) {
  const { summary } = row;
  const towardNext =
    ((EXTRACT_SP - summary.sp_to_next_extraction) / EXTRACT_SP) * 100;
  const remainingSp = Math.max(0, row.target_sp - row.trained_sp);

  return (
    <TableRow>
      <TableCell className="font-medium">
        <Link
          to="/characters/$characterId/extraction"
          params={{ characterId: row.character_id.toString() }}
          className="flex items-center gap-3 hover:underline"
        >
          <CharacterPortrait
            character={{
              character_id: row.character_id,
              character_name: row.character_name,
              unallocated_sp: 0,
              sort_order: 0,
              is_omega: row.is_omega,
            }}
            skillQueue={[
              {
                skillId: 0,
                queuePosition: 0,
                finishedLevel: 0,
              } satisfies SkillQueueItem,
            ]}
            size={32}
          />
          <span>{row.character_name}</span>
        </Link>
      </TableCell>
      <TableCell>
        {accountName ?? <span className="text-muted-foreground">—</span>}
      </TableCell>
      <TableCell>
        <div className="flex items-center gap-2">
          <Link
            to="/plans/$planId"
            params={{ planId: String(row.extraction_plan_id) }}
            className="max-w-[200px] truncate hover:underline"
          >
            {planName ?? `Plan ${row.extraction_plan_id}`}
          </Link>
          {row.extraction_plan_is_default && (
            <Badge variant="outline" className="text-muted-foreground">
              default
            </Badge>
          )}
        </div>
      </TableCell>
      <TableCell className="min-w-[180px]">
        <div className="space-y-1">
          <Bar percent={towardNext} />
          <div className="flex justify-between gap-2 text-xs tabular-nums">
            <span>
              {formatSkillpoints(summary.sp_to_next_extraction)} to go
            </span>
            <Eta sp={summary.sp_to_next_extraction} training={training} />
          </div>
        </div>
      </TableCell>
      <TableCell className="tabular-nums">
        <ReadyOfTotal
          ready={summary.available_extractions}
          total={row.extractions_at_completion}
        />
      </TableCell>
      <TableCell>
        <ProfitOfTotal
          ready={summary.available_extractions}
          total={row.extractions_at_completion}
          profit={profit}
        />
      </TableCell>
      <TableCell className="tabular-nums">
        {remainingSp === 0 ? (
          <span className="text-muted-foreground">Complete</span>
        ) : (
          <div className="flex flex-col text-sm">
            <span>{formatSkillpoints(remainingSp)}</span>
            <span className="text-xs">
              <Eta sp={remainingSp} training={training} />
            </span>
          </div>
        )}
      </TableCell>
    </TableRow>
  );
}

function TableHeadRow() {
  return (
    <TableHeader>
      <TableRow>
        {COLUMNS.map((c) => (
          <TableHead key={c}>{c}</TableHead>
        ))}
      </TableRow>
    </TableHeader>
  );
}

export function ExtractionOverviewTable() {
  const { data: rows, isLoading, error } = useExtractionOverview();
  const { data: accountsData } = useAccountsAndCharacters();
  const { data: plans = [] } = useSkillPlans();
  const overview = useEsiStore((s) => s.overview);
  const [showAll, setShowAll] = useState(false);
  const [basis, setBasis] = useState<InjectorPriceBasis>('buy');
  const market = useExtractionMarketPrices();
  const profit = profitPerExtraction(market.data, basis);

  if (isLoading) {
    return (
      <Card>
        <CardHeader>
          <Skeleton className="h-6 w-48" />
        </CardHeader>
        <CardContent>
          <Table>
            <TableHeadRow />
            <TableBody>
              {[...Array(6)].map((_, i) => (
                <TableRow key={i}>
                  {COLUMNS.map((c) => (
                    <TableCell key={c}>
                      <Skeleton className="h-4 w-24" />
                    </TableCell>
                  ))}
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>
    );
  }

  if (error) {
    return (
      <div className="p-4 text-destructive bg-destructive/10 rounded-md">
        Error loading extraction overview: {String(error)}
      </div>
    );
  }

  const accountByCharacter = new Map<number, string>();
  for (const account of accountsData?.accounts ?? []) {
    for (const c of account.characters) {
      accountByCharacter.set(c.character_id, account.name);
    }
  }
  const characterCount =
    accountByCharacter.size + (accountsData?.unassigned_characters.length ?? 0);
  const planNames = new Map(plans.map((p) => [p.plan_id, p.name]));

  const allRows = rows ?? [];
  // Overview rows exist only for characters with an active, unpaused queue.
  const visible = showAll
    ? allRows
    : allRows.filter((row) => overview[row.character_id] != null);
  const sorted = [...visible].sort(
    (a, b) =>
      b.summary.available_extractions - a.summary.available_extractions ||
      a.summary.sp_to_next_extraction - b.summary.sp_to_next_extraction
  );
  const notSetUp = Math.max(0, characterCount - allRows.length);
  const hidden = allRows.length - sorted.length;

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-4">
        <CardTitle>
          {showAll ? 'Extraction' : 'Currently Training'} ({sorted.length})
        </CardTitle>
        <div className="flex items-center gap-2">
          <Switch
            id="extraction-show-all"
            checked={showAll}
            onCheckedChange={setShowAll}
          />
          <Label htmlFor="extraction-show-all">Show all characters</Label>
        </div>
      </CardHeader>
      <CardContent className="space-y-3">
        <ExtractionMarketSummary
          prices={market.data}
          isLoading={market.isLoading}
          error={market.error}
          basis={basis}
          onBasisChange={setBasis}
        />
        {sorted.length === 0 ? (
          <p className="text-muted-foreground">
            {allRows.length === 0 ? (
              <>
                No characters have an Extraction Plan. Pick a default above, or
                set one on a character&apos;s Extraction tab.
              </>
            ) : (
              <>
                None of the characters with an Extraction Plan are training.
                Turn on &ldquo;Show all characters&rdquo; to see them.
              </>
            )}
          </p>
        ) : (
          <Table>
            <TableHeadRow />
            <TableBody>
              {sorted.map((row) => (
                <ExtractionOverviewTableRow
                  key={row.character_id}
                  row={row}
                  accountName={accountByCharacter.get(row.character_id)}
                  planName={planNames.get(row.extraction_plan_id)}
                  training={overview[row.character_id]}
                  profit={profit}
                />
              ))}
            </TableBody>
            <TotalsRow rows={sorted} profit={profit} />
          </Table>
        )}
        {sorted.length > 0 && <Footnotes hidden={hidden} notSetUp={notSetUp} />}
      </CardContent>
    </Card>
  );
}

function Footnotes({ hidden, notSetUp }: { hidden: number; notSetUp: number }) {
  return (
    <div className="space-y-1 text-xs text-muted-foreground">
      {hidden > 0 && (
        <p>
          {hidden} character{hidden === 1 ? ' is' : 's are'} not training and
          hidden.
        </p>
      )}
      {notSetUp > 0 && (
        <p>
          {notSetUp} character{notSetUp === 1 ? ' has' : 's have'} no Extraction
          Plan.
        </p>
      )}
    </div>
  );
}
