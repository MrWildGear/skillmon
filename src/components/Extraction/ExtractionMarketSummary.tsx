import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Skeleton } from '@/components/ui/skeleton';
import type { ExtractionMarketPrices } from '@/generated/types';
import {
  type InjectorPriceBasis,
  injectorValue,
  profitPerExtraction,
} from '@/lib/extractionMarket';
import { cn, formatIsk } from '@/lib/utils';

export function IskValue({
  isk,
  signed = false,
  className,
}: {
  isk: number | null;
  signed?: boolean;
  className?: string;
}) {
  if (isk == null) {
    return <span className="text-muted-foreground">—</span>;
  }
  return (
    <span
      className={cn(
        'tabular-nums',
        signed && isk > 0 && 'text-status-training',
        signed && isk < 0 && 'text-destructive',
        className
      )}
    >
      {formatIsk(isk)}
    </span>
  );
}

function Stat({
  label,
  hint,
  children,
}: {
  label: string;
  hint: string;
  children: React.ReactNode;
}) {
  return (
    <div className="space-y-0.5">
      <div className="text-xs text-muted-foreground">{label}</div>
      <div className="text-lg font-semibold">{children}</div>
      <div className="text-xs text-muted-foreground">{hint}</div>
    </div>
  );
}

interface Props {
  prices: ExtractionMarketPrices | undefined;
  isLoading: boolean;
  error: unknown;
  basis: InjectorPriceBasis;
  onBasisChange: (basis: InjectorPriceBasis) => void;
}

export function ExtractionMarketSummary({
  prices,
  isLoading,
  error,
  basis,
  onBasisChange,
}: Props) {
  if (error) {
    return (
      <div className="p-3 text-sm text-destructive bg-destructive/10 rounded-md">
        Couldn&apos;t load Jita prices: {String(error)}
      </div>
    );
  }

  const value = (isk: number | null, signed = false) =>
    isLoading ? (
      <Skeleton className="h-6 w-24" />
    ) : (
      <IskValue isk={isk} signed={signed} />
    );

  return (
    <div className="flex flex-wrap items-end justify-between gap-4 rounded-md border p-3">
      <div className="flex flex-wrap gap-8">
        <Stat label="Skill Extractor" hint="Jita 4-4 lowest sell">
          {value(prices?.extractor.sell ?? null)}
        </Stat>
        <Stat
          label="Large Skill Injector"
          hint={
            basis === 'buy' ? 'Jita 4-4 highest buy' : 'Jita 4-4 lowest sell'
          }
        >
          {value(injectorValue(prices, basis))}
        </Stat>
        <Stat label="Profit per extraction" hint="Before fees and taxes">
          {value(profitPerExtraction(prices, basis), true)}
        </Stat>
      </div>
      <div className="space-y-1">
        <Label htmlFor="injector-price-basis" className="text-xs">
          Sell injectors
        </Label>
        <Select
          value={basis}
          onValueChange={(v) => onBasisChange(v as InjectorPriceBasis)}
        >
          <SelectTrigger id="injector-price-basis" className="w-[200px]">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="buy">Instantly (to buy orders)</SelectItem>
            <SelectItem value="sell">Listed (sell order)</SelectItem>
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
