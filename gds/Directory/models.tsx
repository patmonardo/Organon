import * as React from 'react';
import type { ModelReading, RustReading } from './rust-directory.js';

export function Type({ entry, reading }: {
  entry: RustReading; reading?: ModelReading;
}) {
  const { selected, fields } = entry;
  const object = reading?.object;
  const check = object?.check;
  const meta = '/schemas/MetaFrame/';
  return <>
    <small>{selected.form === 'object' ? 'Registered type · Saved BaseFrame' : 'Primitive type'} · {selected.path}</small>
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
      <h2 id="model-spec">Saved ModelSpec</h2>
      <dl>
        <dt>id</dt><dd><code>{object.id}</code></dd>
        <dt>kind</dt><dd><code>{object.kind}</code></dd>
        <dt>input</dt><dd><code>{object.input}</code></dd>
        <dt>output</dt><dd><code>{object.output}</code></dd>
        <dt>description</dt><dd>{object.description ?? 'None recorded'}</dd>
      </dl>
      <h2>Model links</h2>
      {object.seedFeature && <p>Seed · <a href={meta + 'model/model_features?view=data'}>{object.seedFeature}</a>
        {' · '}{object.seedForce}{' · '}
        <a href={meta + 'feature/featstruct_nodes?view=data'}><code>{object.seed}</code></a></p>}
      <nav className="siblings">
        <a href="/models">Models</a>
        <a href={meta + 'model/form_attributes?view=data'}>Form</a>
        <a href={meta + 'model/model_features?view=data'}>Model Features</a>
        <a href={meta + 'feature/features?view=data'}>Features</a>
        <a href={meta + 'plan/steps?view=data'}>{object.planId ?? 'Plans'}</a>
      </nav>
      {object.attributes && <>
        <h2>Check a FeatStruct</h2>
        <form action={selected.path} method="get">
          <input name="mark" aria-label="FeatStruct" defaultValue={reading.mark ?? object.seed ?? ''} maxLength={128} required autoComplete="off" />
          <button>Check</button>
        </form>
        {check && ('error' in check ? <p role="alert">{check.error}</p> :
          <p role="status">{check.grounds.length ? 'Refused · ' + check.grounds.join(', ') : 'Admitted · ' + check.mark}</p>)}
      </>}
    </>}
  </>;
}
