import { runtimeModules } from '../../runtime';
import { DisplayListSchema } from '../../runtime/schema';
import { renderList } from '../../runtime/adapters';
import { H1, Small } from '../../runtime/ui';

export const metadata = { title: 'Runtime' };

export default function RuntimePage() {
  const modules = DisplayListSchema.parse({
    label: 'Installed runtime modules',
    layout: { type: 'grid', alignment: 'start' },
    items: runtimeModules.map(({ id, name, description, path }) => ({
      id, content: { name, description, path },
    })),
  });

  return <main className="mx-auto w-full max-w-6xl space-y-8">
    <header className="flex flex-wrap items-baseline justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">Organon Runtime</H1>
      <Small className="text-slate-600">{runtimeModules.length} modules installed</Small>
    </header>
    {renderList(modules)}
  </main>;
}
