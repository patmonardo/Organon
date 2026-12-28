import * as React from 'react';
import type { ModelReading, RustReading } from './rust-directory';

export function Type({ entry, reading, prefix }: {
  entry: RustReading; reading?: ModelReading; prefix: string;
}) {
  const { selected, fields } = entry;
  const object = reading?.object;
  const check = object?.check;
  const meta = prefix + '/schemas/MetaFrame/';
  return <>
    <small>Type · {selected.path}</small>
    <h1>{selected.name}</h1>
    {fields.length ? <table>
      <thead><tr><th>Field</th><th>Type</th>{object?.attributes && <th>Model Form</th>}</tr></thead>
      <tbody>{fields.map(f => <tr key={f.field}>
        <td><code>{f.field}</code></td>
        <td><a href={f.type.path}>{f.type.name}</a></td>
        {object?.attributes && <td>{object.attributes.filter(a => a.path === f.field)
          .map(a => a.value ?? a.kind).join(' · ') || '—'}</td>}
      </tr>)}</tbody>
    </table> : <p>{selected.form === 'object' ? 'No prescribed columns.' : 'Primitive type · ' + selected.form}</p>}
    {object && <>
      <h2>Model</h2>
      <p>{object.description}</p>
      <nav className="siblings">
        <a href={meta + 'model/model?view=data'}>Model record</a>
        <a href={meta + 'model/form_attributes?view=data'}>Form</a>
        <a href={meta + 'feature/features?view=data'}>Features</a>
        <a href={meta + 'plan/steps?view=data'}>Plan</a>
      </nav>
      {object.attributes && <>
        <h2>Check a mark</h2>
        <form action={selected.path} method="get">
          <input name="mark" aria-label="Mark" defaultValue={reading.mark ?? object.seed ?? ''} maxLength={128} required autoComplete="off" />
          <button>Check</button>
        </form>
        {check && ('error' in check ? <p role="alert">{check.error}</p> :
          <p role="status">{check.grounds.length ? 'Refused · ' + check.grounds.join(', ') : 'Admitted · ' + check.mark}</p>)}
      </>}
    </>}
  </>;
}
