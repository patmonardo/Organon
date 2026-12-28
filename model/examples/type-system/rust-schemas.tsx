import * as React from 'react';
import { ComponentReading, ViewLinks } from './component';
import type { ComponentResult, ComponentView, RustReading } from './rust-directory';

const primary: Record<string, string> = {
  node: 'properties', link: 'properties', path: 'plan',
  feature: 'features', plan: 'steps', corpus: 'documents', language: 'modules', logic: 'admitted',
};

export function Directory({ schemas, path, prefix, type }: Pick<RustReading, 'schemas'> & {
  path: string; prefix: string; type?: string;
}) {
  const groups = new Map<string, Map<string, string>>();
  for (const schema of schemas) {
    const [, , frame, component, table] = schema.path.split('/');
    if (!component) continue;
    if (!groups.has(frame)) groups.set(frame, new Map());
    const entries = groups.get(frame)!;
    if (!entries.has(component) || table === primary[component]) entries.set(component, schema.path);
  }
  const selected = path.split('/')[3];
  const types = schemas.filter(s => s.path.split('/').length === 3);
  return <nav className="directory" aria-label="Directory">
    <section className="types">
      <h2>Types</h2>
      {types.filter(s => s.form === 'object').map(s =>
        <a key={s.path} href={s.path} aria-current={s.path === (type ?? path) ? 'page' : undefined}>{s.name}</a>)}
    </section>
    {[...groups].map(([frame, entries]) => <section key={frame}>
      <h2>{frame}</h2>
      {[...entries].map(([name, url]) =>
        <a key={name} href={name === 'model' ? '/models' : (frame === 'MetaFrame' ? prefix : '') + url + '?view=data'}
          aria-current={selected === name ? 'page' : undefined}>{name[0].toUpperCase() + name.slice(1)}</a>)}
    </section>)}
    <details open={types.some(s => s.path === path && s.form !== 'object')}>
      <summary>Primitives</summary>
      {types.filter(s => s.form !== 'object').map(s =>
        <a key={s.path} href={s.path} aria-current={s.path === path ? 'page' : undefined}>{s.name}</a>)}
    </details>
  </nav>;
}

export function Table({ schemas, selected, fields, view, result, prefix, type, allModels, groups }: RustReading & {
  allModels?: boolean;
  groups?: { id: string; href: string; result: ComponentResult }[];
  prefix: string; type?: string;
  view: ComponentView; result?: ComponentResult;
}) {
  const [, , frame, component] = selected.path.split('/');
  const tables = schemas.filter(s => s.path.startsWith('/schemas/' + frame + '/' + component + '/'));
  function address(table: typeof selected) {
    if (!allModels) return prefix + table.path;
    return table.name === 'model' ? '/models' : '/models/tables/' + table.name;
  }
  const href = address(selected);
  return <div id="table">
    <small>{component === 'model' && !allModels && <><a href="/models">Models</a> / </>}{type && <><a href={type}>{type.split('/').at(-1)}</a> / </>}{frame} / {component}</small>
    <h1>{allModels && selected.name === 'model' ? 'models' : selected.name}</h1>
    {tables.length > 1 && <nav className="siblings" aria-label="Component tables">
      {tables.map(s => <a key={s.path} href={address(s) + '?view=' + view}
        aria-current={selected.path === s.path ? 'page' : undefined}>{s.name}</a>)}
    </nav>}
    {component && <ViewLinks href={href} view={view} />}
    {groups ? groups.map(group => <section key={group.href}>
      <h2><a href={group.href + '?view=' + view}>{group.id}</a></h2>
      <ComponentReading name={component} href={group.href} result={group.result} />
    </section>) : view !== 'schema' ? <ComponentReading name={component} href={href} result={result} /> : <>
      <code>{selected.path}</code>
      {component && <p>{selected.optional ? 'Optional' : 'Required'} table · {selected.open ? 'Open' : 'Closed'} schema</p>}
      {fields.length ? <table>
        <thead><tr><th>Field</th><th>Type</th><th>Polars</th></tr></thead>
        <tbody>{fields.map(f => <tr key={f.field}>
          <td><code>{f.field}</code></td><td><a href={f.type.path}>{f.type.name}</a></td><td>{f.dtype}</td>
        </tr>)}</tbody>
      </table> : <p>{selected.form === 'object' ? 'No prescribed columns.' : 'Primitive type · ' + selected.form}</p>}
    </>}
  </div>;
}
