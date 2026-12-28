'use client';

import { studioHref } from '@/data/directory/studio-links';
import { useRouter } from 'next/navigation';
import Link from 'next/link';
import { RectangleGroupIcon } from '@heroicons/react/24/outline';
import type { Workspace } from '@/model/catalog';
import { FrameTools } from '../frame-tools';
import { Directory, type DirectoryInput } from './directory';
import { Dataset, type DatasetModel } from './dataset';
import { CatalogWorkspace } from './workspace';
import type { StudioCatalogModel } from '@/data/directory/studio-catalog';
import { StudioCatalog } from './studio';
import { Grammar, type GrammarModel } from './grammar';

const tools = {
  workspace: 'Workspace', studio: 'Studio', gql: 'Query', grammar: 'Grammar',
};

export default function Catalog({ model, route }: { model: Workspace | DirectoryInput | DatasetModel | StudioCatalogModel | GrammarModel; route: string }) {
  const router = useRouter();
  const mode = 'studio' in model ? 'workspace' : 'frames' in model ? 'studio'
    : 'directory' in model ? 'gql' : 'lexicon' in model ? 'grammar' : 'dataset';
  const pages = {
    workspace: route, studio: studioHref(), gql: route + '?view=gql', grammar: route + '/grammar',
    dataset: route + '?view=dataset',
  };
  const open = (tool: keyof typeof pages) => router.push(pages[tool]);
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-4">
      <div className="flex items-center gap-3">
        <span className="rounded-xl bg-blue-700 p-2.5 text-white"><RectangleGroupIcon className="size-7" /></span>
        <div>
          <Link href={pages.dataset} prefetch={false} className="block text-xs font-semibold tracking-wider text-blue-700 uppercase">Organon Studio</Link>
          <h1 className="text-3xl font-semibold tracking-tight">Catalog</h1>
        </div>
      </div>
      <nav aria-label="Catalog views" className="flex flex-wrap items-center gap-4">
        {process.env.NODE_ENV === 'development' &&
          <a href="http://127.0.0.1:3387/models" className="text-sm font-medium text-blue-700 hover:underline"
            target="_blank" rel="noopener noreferrer">Type System ↗</a>}
        {mode === 'dataset'
          ? <FrameTools tools={{ ...tools, dataset: 'Directory Dataset' }} mode={mode} open={open}/>
          : <FrameTools tools={tools} mode={mode} open={open}/>}
      </nav>
    </header>
    {'dataset' in model ? <Dataset model={model} /> :
      'lexicon' in model ? <Grammar key={model.initial} model={model} /> :
      'frames' in model ? <StudioCatalog model={model} /> :
      'directory' in model ? <Directory model={model} /> :
      <CatalogWorkspace key={[model.kernel?.branch, model.kernel?.source, model.kernel?.initialFrame].join('/')} {...model} />}
  </main>;
}
