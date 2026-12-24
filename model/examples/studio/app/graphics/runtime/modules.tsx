import type { runtimeModules } from '../../runtime';
import { DisplayListSchema } from '../../runtime/schema';
import { renderList } from '../../runtime/adapters';
import { H1, LinkRenderer, Small } from '../../runtime/ui';
import { methods } from '../../data/pinakes/methods';
import { DirectoryMap } from './pinakes';
import { RuntimeNav } from '../runtime-nav';

export function Modules({ runtime }: { runtime: typeof runtimeModules }) {
  const modules = DisplayListSchema.parse({
    label: 'Installed runtime modules',
    layout: { type: 'grid', alignment: 'start' },
    items: runtime.map(({ id, name, description, path }) => ({
      id, content: { name, description, path },
    })),
  });

  return <main className="mx-auto w-full max-w-6xl space-y-8">
    <header className="flex flex-wrap items-baseline justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">Organon Runtime</H1>
      <Small className="text-slate-600">{runtime.length} modules installed</Small>
    </header>
    <RuntimeNav active="Modules" />
    <DirectoryMap methods={methods} />
    <section className="space-y-3 rounded-xl border border-blue-100 bg-blue-50 p-5">
      <h2 className="text-lg font-semibold">Runtime Browser</h2>
      <p className="text-sm leading-6 text-slate-700">Follow a Plugin from its declaration to the code that runs it. Open the source and bookmark a line to revisit it.</p>
      <div className="flex flex-wrap gap-x-5 gap-y-2 text-sm font-semibold text-blue-700">
        <LinkRenderer link={{ href: "/runtime/map?topic=generation", label: "How Studio is generated", icon: "arrow" }} />
        <LinkRenderer link={{ href: "/runtime/map?topic=dataframe", label: "Trace DataFrame", icon: "arrow" }} />
        <LinkRenderer link={{ href: "/runtime/map?topic=automation", label: "Trace Automation", icon: "arrow" }} />
        <LinkRenderer link={{ href: "/runtime/map?topic=verification", label: "Compare result checks", icon: "arrow" }} />
      </div>
    </section>
    {renderList(modules)}
  </main>;
}
