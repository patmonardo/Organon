import { useState } from 'react';
import type { BaseFrameInput } from './index';
import { Bibframe } from './bibframe';
import { Choices } from './choices';
import { ImageStudy } from './image-study';

const topics = { hubs: 'BIBFRAME Hubs', squares: 'Integer squares' };
const panel = 'min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-5';
const hint = 'text-sm leading-6 text-slate-600';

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
  model: BaseFrameInput; topic: keyof typeof topics; choose: (next: keyof typeof topics) => void;
}) {
  return <div className="space-y-4">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="font-semibold">Finite sets · What counts as one?</h2>
      <Choices label="BaseFrame study" options={topics} value={topic} select={choose} />
    </div>
    {topic === 'hubs' && <Bibframe hol={model.hol} />}
    {topic === 'squares' && <Squares hol={model.hol} />}
  </div>;
}
