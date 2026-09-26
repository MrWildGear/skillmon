import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';
import { useCallback, useEffect, useRef } from 'react';

import { queryKeys } from './queryKeys';

/** Each comparison view persists its own excluded-character list. */
interface ExcludedCharactersScope {
  queryKey: readonly string[];
  getCommand: string;
  setCommand: string;
}

const PLAN_SCOPE: ExcludedCharactersScope = {
  queryKey: queryKeys.excludedComparisonCharacters(),
  getCommand: 'get_excluded_comparison_characters',
  setCommand: 'set_excluded_comparison_characters',
};

export const EXTRACTION_SCOPE: ExcludedCharactersScope = {
  queryKey: queryKeys.excludedExtractionCharacters(),
  getCommand: 'get_excluded_extraction_characters',
  setCommand: 'set_excluded_extraction_characters',
};

export function useExcludedComparisonCharacters(scope = PLAN_SCOPE) {
  return useQuery<number[]>({
    queryKey: scope.queryKey,
    queryFn: () => invoke<number[]>(scope.getCommand),
  });
}

export function useSetExcludedComparisonCharacters(scope = PLAN_SCOPE) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (characterIds: number[]) =>
      invoke<void>(scope.setCommand, { characterIds }),
    onSuccess: (_, characterIds) => {
      queryClient.setQueryData(scope.queryKey, characterIds);
    },
  });
}

/**
 * Returns a callback that synchronously caches the new excluded-character ids and
 * debounces the server write. On unmount, any pending write is flushed fire-and-forget
 * so a rapid toggle-then-navigate doesn't drop the last change.
 */
export function usePersistExcludedComparisonCharacters(
  debounceMs = 250,
  scope = PLAN_SCOPE
) {
  const queryClient = useQueryClient();
  const { mutate } = useSetExcludedComparisonCharacters(scope);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pendingIds = useRef<number[] | null>(null);
  useEffect(
    () => () => {
      if (timer.current) {
        clearTimeout(timer.current);
        timer.current = null;
      }
      if (pendingIds.current !== null) {
        void invoke(scope.setCommand, {
          characterIds: pendingIds.current,
        });
        pendingIds.current = null;
      }
    },
    [scope.setCommand]
  );
  return useCallback(
    (characterIds: number[]) => {
      queryClient.setQueryData(scope.queryKey, characterIds);
      pendingIds.current = characterIds;
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => {
        timer.current = null;
        pendingIds.current = null;
        mutate(characterIds);
      }, debounceMs);
    },
    [queryClient, mutate, debounceMs, scope.queryKey]
  );
}
