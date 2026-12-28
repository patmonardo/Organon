import * as React from 'react';
import type { Directory } from './applications';

export function Registry({ directory, readOnly, error, draft }: {
  directory: Directory; readOnly: boolean; error?: string; draft?: string;
}) {
  const { records, revision } = directory;
  return <>
    <p>Application declarations shared by this Node process. Registration publishes names and checks required paths.
      It does not install software, start services or verify availability.</p>
    {readOnly ? <p className="source">Read-only · Startup declarations</p> :
      <p className="notice">Anyone with local access can change this Registry. Changes last until restart.</p>}
    {error && <p role="alert">{error}</p>}
    <div className="columns registry">
      <section>
        <h2>Registrations · {records.length}</h2>
        {!records.length && <p>No application declarations under <code>/applications</code>.</p>}
        {records.map(({ id, name, source, nodes, bindings }) => <article key={id} aria-label={name}>
          <h3>{name} <small>{source}</small></h3>
          <code>/applications/{id}</code>
          {[{ title: 'Local declarations', entries: nodes }, { title: 'Requires', entries: bindings }].map(({ title, entries }) =>
            <details key={title} open><summary>{title} · {entries.length}</summary>
              {entries.map(n => <a key={n.id} href={'/lookup?' + new URLSearchParams({ key: n.key, label: n.label })}>
                <code>{n.id}</code></a>)}
            </details>)}
          {!readOnly && <form method="post" action="/registry">
            <input type="hidden" name="revision" value={revision} />
            <input type="hidden" name="id" value={id} />
            <button className="secondary" name="action" value="withdraw">Withdraw declaration</button>
          </form>}
        </article>)}
      </section>
      {!readOnly && <section>
        <h2>Register a declaration</h2>
        <p>Supply an application <code>id</code> and <code>name</code>. Optional <code>methods</code> have
          an id and name. List required interface paths in <code>requires</code>.</p>
        <form method="post" action="/registry">
          <input type="hidden" name="revision" value={revision} />
          <label>Declaration · JSON<textarea name="manifest" rows={10} required spellCheck={false} defaultValue={draft} /></label>
          <button name="action" value="register">Register</button>
        </form>
      </section>}
    </div>
  </>;
}
