import * as React from 'react';
import { type Collection, occurrences } from './collect';
import { keyLimit } from './index';

export function Corpus({ data, word }: { data: Collection; word: string }) {
  const { entries, terms, profile, graph, limit } = data;
  const term = terms.indexOf(word.toLowerCase());
  const hits = entries.map(entry => ({ entry, spans: word ? occurrences(entry, term) : [] }))
    .filter(hit => !word || hit.spans.length);
  return <>
    <div className="columns">
      <section>
        <h2>Word index</h2>
        <form method="get" action="/collect">
          <label>Find a word in a name<input name="word" defaultValue={word} maxLength={256} /></label>
          <button>Find</button>
        </form>
        <nav className="terms" aria-label="Indexed words">
          <a href="/collect" aria-current={!word || undefined}>All names</a>
          {terms.map((text, i) => <a key={text} href={'/collect?' + new URLSearchParams({ word: text })}
            aria-current={i === term || undefined}>{text}</a>)}
        </nav>
        <p>LogicFrame indexes whole words in display names. Each search collects the Directory again.</p>
      </section>
      <section>
        <h2>{word ? 'Names containing “' + word + '”' : 'All names'}</h2>
        {hits.length === 0 && <p role="status">No indexed name contains this word.</p>}
        {hits.map(({ entry, spans }) => <article key={entry.path}>
          <h3>{entry.name} <small>{entry.kind}</small></h3>
          <code>{entry.path}</code>
          {spans.length > 0 && <p>{spans.map(({ text, start, end }) =>
            <span key={start}><mark>{text}</mark> · UTF-8 [{start}, {end}) </span>)}</p>}
          <p>{entry.owner ? <>Declared by <code>{entry.owner}</code></> : 'Application root'}</p>
          {entry.key.length <= keyLimit
            ? <a href={'/?' + new URLSearchParams({ key: entry.key, label: entry.kind })}>Resolve {entry.key} →</a>
            : <p>Key exceeds the lookup limit.</p>}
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
        <p>Does any key exceed the lookup limit of {keyLimit} characters?
          <strong> {limit.claims[0].truth ? 'Yes' : 'No'}</strong></p>
        <code>{limit.claims[0].formula}</code>
        {limit.rows.filter(r => r.long).map(r => <p key={r.id}>{r.text} · {r.length} characters</p>)}
      </details>
      <details>
        <summary>GraphFrame · {graph.nodeCount} nodes · {graph.rows.length} containment links</summary>
        {graph.rows.map(({ sourceNodeId, targetNodeId, relationshipType }) =>
          <p key={targetNodeId}><code>{entries[sourceNodeId].path} {relationshipType} {entries[targetNodeId].path}</code></p>)}
      </details>
    </section>
  </>;
}
