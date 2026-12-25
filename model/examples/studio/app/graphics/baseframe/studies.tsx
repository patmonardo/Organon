import { useState } from 'react';
import type { BaseFrameModel } from '@/controller/baseframe';
import { sharedMethods, sharedMethodsStudy } from '@/data/pinakes/baseframe';
import { Bibframe } from './bibframe';
import { Choices } from './choices';
import { ImageStudy } from './image-study';
import { Query } from './gql';

const topics = { hubs: 'BIBFRAME Hubs', methods: 'Pinakes methods', squares: 'Integer squares' };
const panel = 'min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-5';
const hint = 'text-sm leading-6 text-slate-600';

function Methods({ model }: { model: BaseFrameModel }) {
  const registry = model.directory.registry;
  const matches = sharedMethodsStudy(registry);
  const counts = sharedMethodsStudy(registry, 'counts');
  const [view, choose] = useState<'matches' | 'counts'>('counts');
  return <>
    <section className={panel}>
      <h2 className="text-xl font-semibold">Does a method name identify one Directory entry?</h2>
      <p className={hint}>Pinakes organizes Studio into Plugins and their methods. Start with BaseFrame and find methods
        with the same name in other Plugins. P is this set of matches from the Registry.
        Try <code>method[P]</code>, then <code>plugin[P]</code>. Only the pair tells us which entry to open.</p>
      <ImageStudy hol={model.hol} domain={sharedMethods(registry)} identity={m => m.id}
        projections={{ method: m => m.method, plugin: m => m.plugin, entry: m => m.id }}
        describe={m => m.id} />
    </section>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">Check the Registry prediction with a GQL walk</h3>
      <Choices label="Method query" options={{ matches: 'Matches', counts: 'Counts by Plugin' }} value={view} select={choose} />
    </div>
    <p className={hint}>Collect the original query to check it against the declarations. Select a count to follow the paths behind it.
      Edits below run separately from the Registry example above.</p>
    <Query key={view} model={model} study={view === 'counts' ? counts : matches} name={'study-' + view}
      summary={view === 'counts' ? 'Matching methods per Plugin' : 'One row per matching method'} />
  </>;
}

function Squares({ hol }: { hol: string }) {
  const [signed, choose] = useState(true);
  const numbers = Array.from({ length: signed ? 9 : 5 }, (_, i) => signed ? i - 4 : i);
  return <section className={panel}>
    <h2 className="text-xl font-semibold">Can you recover an integer from its square?</h2>
    <p className={hint}>Take P = {'{' + numbers.join(', ') + '}'}. Predict how many squares survive.
      Look for two inputs with the same square, then restrict P to the nonnegative integers in the sample.</p>
    <Choices label="Integer domain" options={{ signed: '−4 to 4', nonnegative: '0 to 4' }}
      value={signed ? 'signed' : 'nonnegative'} select={next => choose(next === 'signed')} />
    <ImageStudy hol={hol} domain={numbers} identity={String} describe={x => 'x = ' + x}
      projections={{ square: x => String(x * x), cube: x => String(x * x * x) }} />
    <p className={hint}>Switch back to the signed domain and try the cube. What information does squaring lose?
      In BIBFRAME, the Hub ID similarly leaves out which Contribution led to it.</p>
  </section>;
}

export function Studies({ model, topic, choose }: {
  model: BaseFrameModel; topic: keyof typeof topics; choose: (next: keyof typeof topics) => void;
}) {
  return <div className="space-y-4">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="font-semibold">Finite sets · What counts as one?</h2>
      <Choices label="BaseFrame study" options={topics} value={topic} select={choose} />
    </div>
    {topic === 'hubs' && <Bibframe hol={model.hol} />}
    {topic === 'methods' && <Methods model={model} />}
    {topic === 'squares' && <Squares hol={model.hol} />}
  </div>;
}
