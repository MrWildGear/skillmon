import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

import type {
  CharacterExtractionComparison,
  ExtractionAnalysis,
} from '@/generated/types';

import { queryKeys } from './queryKeys';
import { useCharacterSkills } from './useCharacterSkills';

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
