import { useState } from 'react';
import { readImage, runImage, type Projections } from '@/data/pinakes/identity';

const code = 'mt-3 overflow-auto rounded-lg bg-slate-950 p-4 text-sm leading-6 text-cyan-100';

export function ImageStudy<T>({ domain, identity, projections, describe, hol, expected, inspect }: {
  domain: readonly T[]; identity: (item: T) => string; projections: Projections<T>;
  describe: (item: T) => string; hol: string; expected?: Record<string, number>;
  inspect?: (item: T) => void;
}) {
  const [name, project] = useState(Object.keys(projections)[0]);
  const [selected, select] = useState<string>();
  const term = readImage(name + '[P]');
  const groups = runImage(term, domain, identity, projections);
  const equal = groups.length === domain.length;
  if (!groups.length) return <p>No inputs in this domain.</p>;
  const [value, witnesses] = groups.find(([v]) => v === selected) ?? groups[0];
  const native = expected?.[name];
  return <section className="min-w-0 space-y-3 text-sm leading-6">
    <div className="flex flex-wrap items-center gap-3 rounded-lg bg-slate-950 p-3 text-white">
      <label className="flex items-center gap-2">SML
        <select className="rounded-md border-0 bg-slate-800 py-1 font-mono text-cyan-100" aria-label="SML projection"
          value={name} onChange={e => { project(e.target.value); select(undefined); }}>
          {Object.keys(projections).map(key => <option key={key} value={key}>{key}[P]</option>)}
        </select>
      </label>
      <span>→ RSX <code className="text-cyan-100">({term.join(' ')})</code></span>
    </div>
    <div aria-live="polite">
      <p className="text-lg font-semibold tabular-nums">{domain.length} inputs → {groups.length} distinct outputs</p>
      <p>{equal ? 'Every input has its own output. This map is injective on P.'
        : 'Different inputs share an output. Each output counts once, however many inputs reach it.'}</p>
      {native !== undefined && (native === groups.length
        ? <p className="text-teal-800">The Kernel recorded the same count of {native}.</p>
        : <p role="alert">The Kernel recorded {native}. Check the projection.</p>)}
    </div>
    <div className="rounded-lg bg-slate-50 p-3">
      <label className="flex flex-wrap items-center gap-2">Inspect an output
        <select className="max-w-full rounded-md border-slate-300 py-1 text-sm" aria-label="Image value"
          value={value} onChange={e => select(e.target.value)}>
          {groups.map(([v, rows]) => <option key={v} value={v}>{v} · {rows.length} {rows.length === 1 ? 'input' : 'inputs'}</option>)}
        </select>
      </label>
      <ul className="mt-2 max-h-44 overflow-auto font-mono text-xs leading-6">
        {witnesses.map(item => <li key={identity(item)}>{inspect
          ? <button className="text-left text-blue-700 hover:underline" onClick={() => inspect(item)}>{describe(item)} → {value}</button>
          : describe(item) + ' → ' + value}</li>)}
      </ul>
    </div>
    <details>
      <summary className="cursor-pointer font-semibold text-blue-800">HOL Light · When are the counts equal?</summary>
      <p className="mt-2">Read IMAGE f p as all the outputs of f on p. CARD counts members of a set.
        For a finite set, the count stays the same exactly when any two inputs with the same output are themselves equal.</p>
      <p className="mt-2">Here f is <code>{name}</code>. {equal
        ? 'Try a different projection or domain to find two inputs that break this condition.'
        : 'Choose any output with two inputs above. Those two inputs are witnesses against injectivity.'}</p>
      <pre className={code} tabIndex={0}>{hol}</pre>
      <p className="mt-2 text-slate-600">The proof covers finite sets. Studio checks the data and the Kernel results separately.</p>
    </details>
  </section>;
}
