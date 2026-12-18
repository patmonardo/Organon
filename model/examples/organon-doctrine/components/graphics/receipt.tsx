'use client';

import { useActionState } from 'react';
import { fit, type FitState } from '@/(controller)/fit';
import type { Proposal } from '@data/schema/doctrine';

export function Receipt({ sort }: { sort: Proposal['provides'] }) {
  const [{ receipt, error }, run, pending] = useActionState<FitState>(fit.bind(null, sort), {});
  return (
    <section aria-live="polite" aria-busy={pending}>
      <div className="flex items-center justify-between flex-wrap gap-3">
        <div>
          <p className="label">MetaFrame</p>
          <h2>{receipt ? 'Fit receipt' : 'Fit the reviewed model'}</h2>
        </div>
        <form action={run}>
          <button type="submit" disabled={pending}>{pending ? 'Running…' : 'Fit ' + sort}</button>
        </form>
      </div>
      {error && <p role="alert">{error}</p>}
      {receipt && <>
        <p className="mt-4">Admitted · {receipt.admitted.join(', ')}</p>
        {receipt.refusals.map(r => (
          <div key={r.feature} className="refusal">
            <b>{r.feature}</b> · {r.reason}
            <p>{r.ground}</p>
          </div>
        ))}
        <div className="overflow-x-auto">
          <table>
            <caption>Output columns{receipt.truncated && ' (sample)'}</caption>
            <tbody>{receipt.columns.map(c => (
              <tr key={c.name}>
                <th scope="row">{c.name}</th>
                {c.values.map((v, i) => <td key={i}>{v ?? '—'}</td>)}
              </tr>
            ))}</tbody>
          </table>
        </div>
        <details><summary>Kernel receipt · JSON</summary><pre>{JSON.stringify(receipt, null, 2)}</pre></details>
      </>}
    </section>
  );
}
