import * as React from 'react';
import { type Collection, occurrences } from './collect';

export function Corpus({ data, word, idl }: { data: Collection; word: string; idl: boolean }) {
  const browse = idl ? '/collect?source=idl' : '/collect';
  const { entries, terms, profile, graph } = data;
  const term = terms.indexOf(word.toLowerCase());
  const hits = entries.map(entry => ({ entry, spans: word ? occurrences(entry, term) : [] }))
    .filter(hit => !word || hit.spans.length);
  return <>
    {idl && <p className="notice"><strong>Collections IDL · Kernel search</strong> Indexing declared names and
      operation signatures with their top-level program and result fields. Application declarations are excluded.</p>}
    <div className="columns">
      <section>
        <h2>Word index</h2>
        <form method="get" action="/collect">
          {idl && <input type="hidden" name="source" value="idl" />}
          <label>Find a word in {idl ? 'the IDL' : 'a name'}<input name="word" defaultValue={word} maxLength={256} /></label>
          <button>Find</button>
        </form>
        <nav className="terms" aria-label="Indexed words">
          <a href={browse} aria-current={!word || undefined}>All entries</a>
          {terms.map((text, i) => <a key={text} href={browse + (idl ? '&' : '?') + new URLSearchParams({ word: text })}
            aria-current={i === term || undefined}>{text}</a>)}
        </nav>
        <p>LogicFrame indexes whole words. Each search collects the local declarations again.</p>
      </section>
      <section>
        <h2>{word ? 'Entries containing “' + word + '”' : 'All entries'}</h2>
        {hits.length === 0 && <p role="status">No indexed entry contains this word.</p>}
        {hits.map(({ entry, spans }) => <article key={entry.path}>
          <h3>{entry.name} <small>{entry.kind}</small></h3>
          <code>{entry.path}</code>
          {spans.length > 0 && <p>{spans.map(({ text, start, end }) =>
            <span key={start}><mark>{text}</mark> · UTF-8 [{start}, {end}) </span>)}</p>}
          <p>{entry.owner ? <>Parent <code>{entry.owner}</code></> : 'Directory root'}</p>
          <a href={'/lookup?' + new URLSearchParams({ key: entry.key, label: entry.kind })}>Resolve {entry.key} →</a>
        </article>)}
      </section>
    </div>
    <section className="evidence">
      <h2>Collection details</h2>
      <p className="source">Kernel · {data.source.port} · {data.source.mode}</p>
      <details>
        <summary>DataFrame · {entries.length} declarations</summary>
        <table>
          <thead><tr><th>Column</th><th>Type</th><th>Distinct</th><th>Nulls</th></tr></thead>
          <tbody>{profile.map(field => <tr key={field.name}><td>{field.name}</td><td>{field.dtype}</td>
            <td>{field.distinct}</td><td>{field.nulls}</td></tr>)}</tbody>
        </table>
      </details>
      <details>
        <summary>LogicFrame · {terms.length} distinct words</summary>
        <p>Each declaration supplies one document. Repeated words keep their individual byte positions.</p>
      </details>
      <details>
        <summary>GraphFrame · {graph.nodeCount} nodes · {graph.rows.length} containment links</summary>
        {graph.rows.map(({ sourceNodeId, targetNodeId, relationshipType }) =>
          <p key={targetNodeId}><code>{entries[sourceNodeId].path} {relationshipType} {entries[targetNodeId].path}</code></p>)}
      </details>
    </section>
  </>;
}
