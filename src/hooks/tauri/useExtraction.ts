import {
  type QueryClient,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

import type {
  CharacterExtractionComparison,
  ExtractionAnalysis,
  ExtractionDefaults,
  ExtractionMarketPrices,
  ExtractionOverviewRow,
} from '@/generated/types';
import { useEsiStore } from '@/stores/esiStore';

import { queryKeys } from './queryKeys';
import { useCharacterSkills } from './useCharacterSkills';

function invalidateExtractionResults(queryClient: QueryClient) {
  queryClient.invalidateQueries({
    queryKey: queryKeys.extractionAnalysisRoot(),
  });
  queryClient.invalidateQueries({
    queryKey: queryKeys.extractionComparisonAllRoot(),
  });
  queryClient.invalidateQueries({
    queryKey: queryKeys.extractionOverview(),
  });
}

export function useExtractionAnalysis(characterId: number | null) {
  // Keyed on trained SP so the analysis refetches whenever a skills refresh changes it.
  const { data: skills } = useCharacterSkills(characterId);
  const totalSp = skills?.totalSp ?? null;

  return useQuery<ExtractionAnalysis | null>({
    queryKey: [...queryKeys.extractionAnalysis(characterId), totalSp],
    queryFn: async () => {
      if (!characterId) {
        return null;
      }
      return invoke<ExtractionAnalysis>('get_extraction_analysis', {
        characterId,
      });
    },
    enabled: characterId !== null,
    // Derived from editable plans, so never serve a cached copy.
    staleTime: 0,
    // The global keepPreviousData would show another character's analysis while switching.
    placeholderData: (previous, previousQuery) =>
      previousQuery?.queryKey[1] === characterId ? previous : undefined,
  });
}

export function useExtractionOverview() {
  // Keyed on every character's trained SP so a skills refresh refetches it.
  const spFingerprint = useEsiStore((s) =>
    Object.entries(s.skills)
      .map(([id, slice]) => `${id}:${slice.data?.totalSp ?? ''}`)
      .join(',')
  );

  return useQuery<ExtractionOverviewRow[]>({
    queryKey: [...queryKeys.extractionOverview(), spFingerprint],
    queryFn: () => invoke<ExtractionOverviewRow[]>('get_extraction_overview'),
    // Derived from editable plans, so never serve a cached copy.
    staleTime: 0,
  });
}

export function useExtractionMarketPrices() {
  return useQuery<ExtractionMarketPrices>({
    queryKey: queryKeys.extractionMarketPrices(),
    queryFn: () =>
      invoke<ExtractionMarketPrices>('get_extraction_market_prices'),
    // ESI caches market orders for 5 minutes; the backend serves its cache until then.
    staleTime: 5 * 60 * 1000,
  });
}

export function useExtractionDefaults() {
  return useQuery<ExtractionDefaults>({
    queryKey: queryKeys.extractionDefaults(),
    queryFn: () => invoke<ExtractionDefaults>('get_extraction_defaults'),
  });
}

export function useSetExtractionDefaults() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async (params: {
      masterPlanId: number | null;
      extractionPlanId: number | null;
    }) => {
      return invoke<void>('set_extraction_defaults', {
        masterPlanId: params.masterPlanId,
        extractionPlanId: params.extractionPlanId,
      });
    },
    onSuccess: () => {
      queryClient.invalidateQueries({
        queryKey: queryKeys.extractionDefaults(),
      });
      invalidateExtractionResults(queryClient);
    },
  });
}

export function useSetCharacterExtractionPlans() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async (params: {
      characterId: number;
      masterPlanId: number | null;
      extractionPlanId: number | null;
    }) => {
      return invoke<void>('set_character_extraction_plans', {
        characterId: params.characterId,
        masterPlanId: params.masterPlanId,
        extractionPlanId: params.extractionPlanId,
      });
    },
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({
        queryKey: queryKeys.extractionAnalysis(variables.characterId),
      });
      queryClient.invalidateQueries({
        queryKey: queryKeys.extractionComparisonAllRoot(),
      });
      queryClient.invalidateQueries({
        queryKey: queryKeys.extractionOverview(),
      });
    },
  });
}

export function useExtractionComparisonAll(planId: number | null) {
  return useQuery<CharacterExtractionComparison[]>({
    queryKey: queryKeys.extractionComparisonAll(planId),
    queryFn: () =>
      invoke<CharacterExtractionComparison[]>(
        'compare_extraction_with_all_characters',
        { planId }
      ),
    enabled: planId !== null,
    // Derived from the plan's entries, so never serve a cached copy.
    staleTime: 0,
    // The global keepPreviousData would show the previous plan's results while switching.
    placeholderData: () => undefined,
  });
}
