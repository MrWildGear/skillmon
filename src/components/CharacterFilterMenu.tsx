import { Filter } from 'lucide-react';
import { useMemo } from 'react';

import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useAccountsAndCharacters } from '@/hooks/tauri/useAccountsAndCharacters';

interface FilterableCharacter {
  character_id: number;
  character_name: string;
}

interface CharacterFilterMenuProps<T extends FilterableCharacter> {
  characters: T[];
  excludedCharacterIds: Set<number>;
  onExcludedChange: (characterIds: number[]) => void;
}

export function CharacterFilterMenu<T extends FilterableCharacter>({
  characters,
  excludedCharacterIds,
  onExcludedChange,
}: CharacterFilterMenuProps<T>) {
  const { data: accountsData } = useAccountsAndCharacters();

  const groups = useMemo(() => {
    if (!accountsData) {
      return [{ label: 'All Characters', characters }];
    }
    const byId = new Map(characters.map((c) => [c.character_id, c]));
    const result: { label: string; characters: T[] }[] = [];

    for (const account of accountsData.accounts) {
      const chars = account.characters
        .map((c) => byId.get(c.character_id))
        .filter((c): c is T => c !== undefined);
      if (chars.length > 0) {
        result.push({ label: account.name, characters: chars });
      }
    }

    const unassigned = accountsData.unassigned_characters
      .map((c) => byId.get(c.character_id))
      .filter((c): c is T => c !== undefined);
    if (unassigned.length > 0) {
      result.push({ label: 'Unassigned', characters: unassigned });
    }

    return result;
  }, [characters, accountsData]);

  const toggleCharacter = (characterId: number) => {
    const next = new Set(excludedCharacterIds);
    if (next.has(characterId)) {
      next.delete(characterId);
    } else {
      next.add(characterId);
    }
    onExcludedChange(Array.from(next));
  };

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm">
          <Filter className="mr-2 h-4 w-4" />
          Filter Characters ({characters.length - excludedCharacterIds.size})
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-56">
        <DropdownMenuItem
          onSelect={(e) => {
            e.preventDefault();
            onExcludedChange([]);
          }}
        >
          Select All
        </DropdownMenuItem>
        <DropdownMenuItem
          onSelect={(e) => {
            e.preventDefault();
            onExcludedChange(characters.map((c) => c.character_id));
          }}
        >
          Select None
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        {groups.map((group, i) => (
          <DropdownMenuGroup key={group.label}>
            {i > 0 && <DropdownMenuSeparator />}
            <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
            {group.characters.map((c) => (
              <DropdownMenuCheckboxItem
                key={c.character_id}
                checked={!excludedCharacterIds.has(c.character_id)}
                onCheckedChange={() => toggleCharacter(c.character_id)}
                onSelect={(e) => e.preventDefault()}
              >
                {c.character_name}
              </DropdownMenuCheckboxItem>
            ))}
          </DropdownMenuGroup>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
