import { createFileRoute } from '@tanstack/react-router';

import { ExtractionOverviewTable } from '@/components/Extraction/ExtractionOverviewTable';
import { ExtractionDefaultPickers } from '@/components/Extraction/ExtractionPlanPickers';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { ScrollArea } from '@/components/ui/scroll-area';

function ExtractionPage() {
  return (
    <ScrollArea className="h-full">
      <div className="container mx-auto p-4 space-y-6">
        <Card>
          <CardHeader>
            <CardTitle>Default Plans</CardTitle>
          </CardHeader>
          <CardContent>
            <ExtractionDefaultPickers />
          </CardContent>
        </Card>
        <ExtractionOverviewTable />
      </div>
    </ScrollArea>
  );
}

export const Route = createFileRoute('/extraction')({
  component: ExtractionPage,
});
