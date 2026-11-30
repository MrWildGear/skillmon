import { describe, expect, it } from 'vitest';

import type { ExtractionMarketPrices } from '@/generated/types';
import { profitPerExtraction } from '@/lib/extractionMarket';
import { formatIsk } from '@/lib/utils';

const prices: ExtractionMarketPrices = {
  extractor: { type_id: 40519, sell: 300_000_000, buy: 280_000_000 },
  injector: { type_id: 40520, sell: 800_000_000, buy: 750_000_000 },
};

describe('profitPerExtraction', () => {
  it('values injectors against the chosen order book and extractors at sell', () => {
    expect(profitPerExtraction(prices, 'buy')).toBe(450_000_000);
    expect(profitPerExtraction(prices, 'sell')).toBe(500_000_000);
  });

  it('is unknown when either side has no orders', () => {
    expect(profitPerExtraction(undefined, 'buy')).toBeNull();
    expect(
      profitPerExtraction({ ...prices, extractor: { type_id: 40519 } }, 'buy')
    ).toBeNull();
  });
});

describe('formatIsk', () => {
  it('abbreviates and keeps the sign', () => {
    expect(formatIsk(1_234_000_000)).toBe('1.23B ISK');
    expect(formatIsk(-450_000_000)).toBe('-450.0M ISK');
    expect(formatIsk(999)).toBe('999 ISK');
  });
});
