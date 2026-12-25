'use client';

import { useState } from 'react';
import Link from 'next/link';
import type { MetaFrameModel } from '@/controller/metaframe';
import { checkCoverage, coverage, directory, initial } from '@/data/metaframe/supplier-coverage';
import { message } from '../operations';

type Evidence = Awaited<ReturnType<typeof checkCoverage>>;
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-5';

export function SupplierCoverage({ model }: { model: MetaFrameModel }) {
  const [active, setActive] = useState(initial);
  const [evidence, record] = useState<Evidence>();
  const [error, fail] = useState('');
  const [busy, setBusy] = useState(false);
  const { products, gaps, candidates } = coverage(active);
  function select(ids: string[]) {
    setActive(ids);
    record(undefined);
    fail('');
  }
  async function check() {
    setBusy(true);
    fail('');
    record(undefined);
    try { record(await checkCoverage(model.collect, active)); }
    catch (cause) { fail(message(cause)); }
    finally { setBusy(false); }
  }
  return <section className="space-y-4 text-sm">
    <header className="space-y-1">
      <h2 className="text-xl font-semibold">Supplier coverage</h2>
      <p className="text-slate-600">Choose available suppliers to see which products they cover. This study uses sample offers and leaves saved records unchanged.</p>
      <Link href="/logicframe?study=suppliers" className="inline-block font-medium text-blue-700 hover:underline">Ask LogicFrame about these offers →</Link>
    </header>
    <fieldset disabled={busy} className="grid min-w-0 items-start gap-4 lg:grid-cols-[2fr_3fr]">
      <div className={panel}>
        <header className="flex items-center justify-between gap-3">
          <h3 className="text-base font-semibold">Available suppliers</h3>
          <button className="font-medium text-blue-700" onClick={() => select(initial)}>Reset</button>
        </header>
        <div className="mt-3 divide-y divide-slate-100">
          {directory.map(({ id, name, products }) => <label key={id} className="flex cursor-pointer items-center gap-3 py-3">
            <input type="checkbox" aria-label={name} checked={active.includes(id)} className="size-4 rounded border-slate-300 text-teal-700"
              onChange={e => select(e.target.checked ? [...active, id] : active.filter(x => x !== id))} />
            <span><span className="block font-medium">{name}</span>
              <span className="text-xs text-slate-600">{products.join(' · ')}</span></span>
          </label>)}
        </div>
      </div>
      <div className={panel}>
        <h3 className="text-base font-semibold" aria-live="polite">{products.length - gaps.length} of {products.length} products covered</h3>
        <div className="my-4 flex gap-1.5" aria-hidden="true">{products.map(p =>
          <span key={p.product} className={'h-2 flex-1 rounded-full ' + (p.sources.length ? 'bg-teal-600' : 'bg-amber-300')} />)}</div>
        <dl className="divide-y divide-slate-100">{products.map(({ product, sources }) =>
          <div key={product} className="grid grid-cols-[6rem_1fr] gap-3 py-2.5">
            <dt className="font-medium">{product}</dt>
            <dd className={sources.length ? 'text-slate-600' : 'font-semibold text-amber-800'}>
              {sources.map(s => s.name).join(', ') || 'No available supplier'}
            </dd>
          </div>)}</dl>
        <div className="mt-3 rounded-lg bg-slate-50 p-4">
          <h4 className="font-semibold">{gaps.length ? 'Who can fill the gaps?' : 'All products have a supplier'}</h4>
          {candidates.map(s => <div key={s.id} className="mt-3 flex items-center justify-between gap-3">
            <div><p>{s.name}</p><p className="text-xs text-slate-600">{s.fills.join(' · ')}</p></div>
            <button onClick={() => select([...active, s.id])} className="rounded-md border border-slate-300 bg-white px-3 py-1 font-semibold text-blue-700" aria-label={'Add ' + s.name}>Add</button>
          </div>)}
        </div>
      </div>
    </fieldset>
    <div className={panel + ' space-y-3'}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div><h3 className="font-semibold">Relation · Supplier × Product</h3>
          <p className="mt-1 text-slate-600">The first Plan finds covered products. The second runs in reverse for missing products.</p></div>
        <button disabled={busy} onClick={check} className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white disabled:opacity-60">
          {busy ? 'Checking…' : 'Check coverage with Kernel'}</button>
      </div>
      {error && <p role="alert" className="text-rose-800">{error}</p>}
      {evidence && <>
        <p role="status" className="font-medium text-teal-800">{model.transport} · Both Plans agree with the preview.</p>
        <details><summary className="cursor-pointer text-blue-700">Inspect both Plans and results</summary>
          <pre className="mt-3 max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 text-xs text-slate-50">{JSON.stringify(evidence, null, 2)}</pre>
        </details>
      </>}
    </div>
  </section>;
}
