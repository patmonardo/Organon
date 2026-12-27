import { useState } from 'react';
import { Choices } from './choices';
import { ImageStudy } from './image-study';

const panel = 'min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-5';
const hint = 'text-sm leading-6 text-slate-600';

export function Squares({ hol }: { hol: string }) {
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
    <p className={hint}>Switch back to the signed domain and try the cube. What information does squaring lose?</p>
  </section>;
}
