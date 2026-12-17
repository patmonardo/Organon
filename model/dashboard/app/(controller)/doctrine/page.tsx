import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { headers } from 'next/headers';
import { notFound } from 'next/navigation';
import { ModelDraft } from '@organon/model/sdsl/analytics-sml';
import { isWorkbenchHost } from '@model/graph-workbench';
import { ModelWorkbench } from '@view/model-builder';

export const metadata = { title: 'Doctrine Workbench · Organon Dashboard' };

export default async function Doctrine({ searchParams }: {
  searchParams: Promise<{ example?: string | string[]; view?: string | string[] }>;
}) {
  const { example, view } = await searchParams;
  if (example === undefined && view !== 'library') {
    const enabled = !!process.env.ORGANON_APP_TOKEN && isWorkbenchHost((await headers()).get('host'));
    if (enabled || view === 'model' || view === 'designer') {
      const path = join(process.cwd(), '../../gds/Doctrine/DATASET/model.json');
      const initial = ModelDraft.parse(JSON.parse(readFileSync(path, 'utf8')));
      return <ModelWorkbench initial={initial} enabled={enabled} design={view === 'designer'} />;
    }
  }
  const { doctrineCollection } = await import('@model/doctrine-catalog');
  const { DoctrineWorkbench } = await import('@view/doctrine-workbench');
  const collection = doctrineCollection();
  if (example !== undefined && (typeof example !== 'string' || !collection.entries.some(e => e.example === example))) {
    notFound();
  }
  return <DoctrineWorkbench key={example} collection={collection} initial={example} />;
}
