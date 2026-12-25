import { useState } from 'react';
import type { Studies, Study } from '@/schema/baseframe';
import { CheckCircleIcon } from '@heroicons/react/24/outline';
import { Choices } from '../baseframe/choices';

type Recording = Studies[Study]['plan'];
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4 sm:p-5';
const hint = 'mt-1 text-sm leading-6 text-slate-600';
const code = 'max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 font-mono text-xs leading-6 whitespace-pre-wrap text-cyan-100';

function Operations({ items, index, select }: {
  items: { kind: string }[]; index: number; select: (i: number) => void;
}) {
  return <div>
    <p className="mb-2 text-xs font-medium text-slate-600">Depth-first · Output to sources</p>
    <div role="group" aria-label="Operations" className="max-h-44 overflow-auto rounded-lg border border-slate-200 lg:max-h-80">
      {items.map(({ kind }, i) => <button type="button" key={i} onClick={() => select(i)} aria-pressed={i === index}
        className="flex w-full gap-3 px-3 py-2 text-left font-mono text-xs hover:bg-slate-100 aria-pressed:bg-blue-700 aria-pressed:text-white">
        <span className="opacity-80">{String(i + 1).padStart(2, '0')}</span>{kind}
      </button>)}
    </div>
  </div>;
}

// Curated readings of Doctrine 034. Locate them by the recorded operands
// instead of assuming the operations occupy fixed positions in a plan.
function reading({ kind, reads }: Recording['lazy'][number]) {
  const inputs = reads.join(' ');
  if (kind === 'Filter' && inputs === 'n0_id n2_id') {
    return ['Same Token', 'The two appearances of t become n0_id and n2_id. Equality excludes a return to t2 even though it shares the Lemma.'];
  }
  if (kind === 'Filter' && inputs === 'l0_id l0_kind l1_id l1_kind') {
    return ['Distinct Links', 'The two hops bind r and s. This predicate rules out retracing the same Link, so the walk via a must return via b.'];
  }
  if (kind === 'GroupBy' && reads.includes('word')) {
    return ['Count Tokens', 'Group by word and count occurrences. The list expressions retain the contributing Token bindings.'];
  }
  if (kind === 'HStack' && inputs === '__fq_with_1') {
    return ['Probability', 'Polars casts the count to Float64 and divides it by the eight source Tokens.'];
  }
  if (kind === 'HStack' && inputs === '__fq_with_0 __fq_with_1 __fq_with_2') {
    return ['Surprisal', 'The last expression converts probability to bits with a base-two logarithm and rounds to three decimal places.'];
  }
}

export function Computation({ plan }: { plan: Recording }) {
  const readings = plan.lazy.map(reading);
  const [index, setIndex] = useState(() => Math.max(0, readings.findIndex(Boolean)));
  const step = plan.lazy[index];
  return <section className={panel}>
    <h2 className="font-semibold">Link · Deferred computation</h2>
    <p className={hint}>Select a LazyFrame operation to read its Polars expressions. The Runner uses internal columns to keep the original bindings alongside the public result.</p>
    <div className="mt-3 flex flex-wrap gap-2">
      {readings.map((entry, i) => entry && <button key={i} type="button" onClick={() => setIndex(i)}
        className="rounded-lg border border-blue-200 px-3 py-2 text-sm text-blue-800 hover:bg-blue-50 aria-pressed:bg-blue-100"
        aria-pressed={i === index}>{entry[0]}</button>)}
    </div>
    <div className="mt-4 grid gap-4 lg:grid-cols-[13rem_1fr]">
      <Operations items={plan.lazy} index={index} select={setIndex} />
      <div className="min-w-0 space-y-2" aria-live="polite">
        <h3 className="text-sm font-medium">{step.kind} · {step.expressions.length} {step.expressions.length === 1 ? 'expression' : 'expressions'}</h3>
        {step.reads.length > 0 && <p className={hint}>Reads <code className="text-xs">{step.reads.join(', ')}</code></p>}
        {step.expressions.length
          ? <pre aria-label="Polars expressions" tabIndex={0} className={code}>{step.expressions.join('\n\n')}</pre>
          : <p className={hint}>This operation carries no expressions in the recording.</p>}
        {readings[index] && <p className={hint}>{readings[index][1]}</p>}
        {step.kind === 'Join' && <p className={hint}>Read the two join keys together to see how an endpoint binds to a Node.</p>}
      </div>
    </div>
  </section>;
}

const modes = { resolvedOps: 'Resolved', optimizedOps: 'Optimized' };
export function Plan({ plan }: { plan: Recording }) {
  const [mode, setMode] = useState<keyof typeof modes>('resolvedOps');
  const [index, setIndex] = useState(0);
  const ops = plan[mode];
  const step = ops[index];
  return <section className={panel}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="font-semibold">Path · Logical plan</h2>
      <Choices label="Plan stage" options={modes} value={mode} select={m => { setMode(m); setIndex(0); }} />
    </div>
    <p className={hint}>Polars resolved {plan.resolvedOps.length} operations and retained {plan.optimizedOps.length} after optimization.
      Both output schemas match the collected Node. Each list follows its own plan tree.</p>
    <div className="mt-4 grid gap-4 lg:grid-cols-[13rem_1fr]">
      <Operations key={mode} items={ops} index={index} select={setIndex} />
      <div aria-live="polite" className="min-w-0 space-y-3 text-sm">
        <h3 className="font-medium">{modes[mode]} · {step.kind}</h3>
        <p>Expression inputs</p>
        <code className="block font-mono text-xs leading-5 text-slate-600">{step.reads.join(', ') || 'No column references'}</code>
        <p>Output schema · {step.fields.length} columns</p>
        <div className="flex max-h-56 flex-wrap gap-2 overflow-auto">
          {step.fields.map(f => <code key={f.name} className="rounded-md bg-blue-50 px-2 py-1 text-xs text-blue-900">
            {f.name} <span className="text-slate-600">{f.dtype}</span>
          </code>)}
        </div>
      </div>
    </div>
    <details className="mt-4 border-t border-slate-200 pt-4 text-sm">
      <summary className="cursor-pointer font-medium">Compare authored and optimized plans</summary>
      <div className="mt-3 grid gap-3 xl:grid-cols-2">
        {(['authored', 'optimized'] as const).map(key => <div key={key} className="min-w-0">
          <h3 className="mb-2 font-medium capitalize">{key}</h3>
          <pre tabIndex={0} className={code}>{plan[key]}</pre>
        </div>)}
      </div>
    </details>
    <Replay plan={plan} />
  </section>;
}

function Replay({ plan }: { plan: Recording }) {
  const matches = plan.result === plan.replay;
  return <details className="mt-4 text-sm">
      <summary className="cursor-pointer font-medium">
        {matches && <CheckCircleIcon className="mr-1 inline size-5 text-teal-700" />}
        Path replay · {matches ? 'Fingerprints match' : 'Fingerprints differ'}
      </summary>
      <p className="mt-3 text-slate-600">Rust collected the saved query plan again and compared the two result tables.
        The original bindings come from the first run.</p>
      <dl className="mt-2 grid grid-cols-[auto_1fr] gap-2 text-xs">
        <dt>Result</dt><dd className="break-all font-mono">{plan.result}</dd>
        <dt>Replay</dt><dd className="break-all font-mono">{plan.replay}</dd>
      </dl>
    </details>;
}
