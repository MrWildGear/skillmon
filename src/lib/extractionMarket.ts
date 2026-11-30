import type { ExtractionMarketPrices } from '@/generated/types';

/** Which Jita order book a Large Skill Injector is valued against. */
export type InjectorPriceBasis = 'buy' | 'sell';

export function injectorValue(
  prices: ExtractionMarketPrices | undefined,
  basis: InjectorPriceBasis
): number | null {
  return prices?.injector[basis] ?? null;
}

/** One Large Skill Injector's value minus the Skill Extractor bought to make it. */
export function profitPerExtraction(
  prices: ExtractionMarketPrices | undefined,
  basis: InjectorPriceBasis
): number | null {
  const injector = injectorValue(prices, basis);
  const extractor = prices?.extractor.sell ?? null;
  if (injector == null || extractor == null) return null;
  return injector - extractor;
}
