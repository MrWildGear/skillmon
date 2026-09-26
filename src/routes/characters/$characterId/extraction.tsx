import { createFileRoute } from '@tanstack/react-router';

import { SkillExtraction } from '@/components/Extraction';

function CharacterExtractionPage() {
  const { characterId } = Route.useParams();
  return <SkillExtraction characterId={Number(characterId)} />;
}

export const Route = createFileRoute('/characters/$characterId/extraction')({
  component: CharacterExtractionPage,
});
