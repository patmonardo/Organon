import * as React from 'react';
import { ComponentReading, ViewLinks } from './component.js';
import type { ComponentResult, ComponentView, RustReading } from './rust-directory.js';

const primary: Record<string, string> = {
  node: 'properties', link: 'properties', path: 'plan',
  feature: 'features', language: 'structures',
};

export function Directory({ schemas, path }: Pick<RustReading, 'schemas'> & {
  path: string;
}) {
  const groups = new Map<string, Map<string, string>>();
  for (const schema of schemas) {
    const [, , frame, component, table] = schema.path.split('/');
    if (!component) continue;
    if (!groups.has(frame)) groups.set(frame, new Map());
    const entries = groups.get(frame)!;
    if (schema.specRoot || !entries.has(component) || table === primary[component]) entries.set(component, schema.path);
  }
  const selected = path.split('/')[3];
  const types = schemas.filter(s => s.path.split('/').length === 3);
  return <nav className="directory" aria-label="Directory">
    <section className="types">
      <h2>Types</h2>
      {types.filter(s => s.form === 'object').map(s =>
        <a key={s.path} href={s.path} aria-current={s.path === path ? 'page' : undefined}>{s.name}</a>)}
    </section>
    {[...groups].map(([frame, entries]) => <section key={frame}>
      <h2>{frame}</h2>
      {[...entries].map(([name, url]) =>
        <a key={name} href={url}
          aria-current={selected === name ? 'page' : undefined}>{name[0].toUpperCase() + name.slice(1)}</a>)}
    </section>)}
    <details open={types.some(s => s.path === path && s.form !== 'object')}>
      <summary>Primitives</summary>
      {types.filter(s => s.form !== 'object').map(s =>
        <a key={s.path} href={s.path} aria-current={s.path === path ? 'page' : undefined}>{s.name}</a>)}
    </details>
  </nav>;
}

export function Table({ schemas, selected, fields, view, result }: RustReading & {
  view: ComponentView; result?: ComponentResult;
}) {
  const [, , frame, component] = selected.path.split('/');
  const tables = schemas.filter(s => s.path.startsWith('/schemas/' + frame + '/' + component + '/'));
  function address(table: typeof selected) {
    if (component !== 'model') return table.path;
    return table.specRoot ? '/models' : '/models/tables/' + table.name;
  }
  const href = address(selected);
  const extra = result?.state === 'schema'
    ? result.columns.filter(c => !fields.some(f => f.field === c.name)) : [];
  return <div id="table">
    <small>{frame} / {component} · {view === 'schema' ? 'Live Rust declaration'
      : view === 'data' ? 'Saved Dataset' : 'Reconstruction from saved tables'}</small>
    <h1>{selected.name}</h1>
    {tables.length > 1 && <nav className="siblings" aria-label="Component tables">
      {tables.map(s => <a key={s.path} href={address(s) + '?view=' + view}
        aria-current={selected.path === s.path ? 'page' : undefined}>{s.name}</a>)}
    </nav>}
    {component && <ViewLinks href={href} view={view} />}
    {view !== 'schema' ? <ComponentReading name={component} href={href} result={result} /> : <>
      <code>{selected.path}</code>
      <p>{selected.specRoot ? 'Required specification' : selected.optional ? 'Optional table' : 'Required table'} · {selected.open ? 'Open' : 'Closed'} schema</p>
      {component === 'model' && selected.specRoot &&
        <p>Each row stores a <strong>ModelSpec</strong> alongside the Plan reference and Form flag.
          Open <a href="/models">Data</a> and select a Model ID to inspect its specification.</p>}
      {fields.length ? <table>
        <thead><tr><th>Declared field</th><th>Type</th><th>Polars</th></tr></thead>
        <tbody>{fields.map(f => <tr key={f.field}>
          <td><code>{f.field}</code></td><td><a href={f.type.path}>{f.type.name}</a></td><td>{f.dtype}</td>
        </tr>)}</tbody>
      </table> : <p>{selected.form === 'object' ? 'No prescribed columns.' : 'Primitive type · ' + selected.form}</p>}
      {extra.length > 0 && <table>
        <thead><tr><th>Additional saved column</th><th>Polars</th></tr></thead>
        <tbody>{extra.map(c => <tr key={c.name}>
          <td><code>{c.name}</code></td><td>{c.dtype}</td>
        </tr>)}</tbody>
      </table>}
      {result?.state === 'absent' && <p className="source">No {component} tables are saved in this Dataset.</p>}
      {result?.state === 'omitted' && <p className="source">This optional table was omitted.</p>}
      {selected.open && !result && <p role="alert">Could not read the saved columns.</p>}
    </>}
  </div>;
}
