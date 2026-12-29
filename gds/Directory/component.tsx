import * as React from 'react';
import { componentView, type ComponentResult, type ComponentView } from './rust-directory.js';

export function ViewLinks({ href, view }: { href: string; view: ComponentView }) {
  return <nav className="view-links" aria-label="Component view">
    {componentView.options.map(key => <a key={key} href={href + '?view=' + key + '#table'}
      aria-current={view === key ? 'page' : undefined}>{key[0].toUpperCase() + key.slice(1)}</a>)}
  </nav>;
}

function label(key: string) {
  return key[0].toUpperCase() + key.slice(1).replace(/_id$/, ' ID').replaceAll('_', ' ');
}

export function ComponentReading({ name, href, result }: {
  name: string; href: string; result?: ComponentResult;
}) {
  const title = name[0].toUpperCase() + name.slice(1);
  if (!result) return <p role="alert">Rust could not read the saved data. Check the Component files and the server log.</p>;
  switch (result.state) {
    case 'absent':
      return <p className="notice">No standalone {title} object is stored in this Dataset. Its table declarations are available under Schema.</p>;
    case 'omitted':
      return <p className="notice">This optional table was omitted when the {title} object was saved.</p>;
    case 'object':
      return <>
        <h3>{title} object</h3>
        <p>Rust reconstructed the whole Component from its saved tables.</p>
        <dl className="spec object-facts">
          {Object.entries(result.facts).map(([key, value]) => <React.Fragment key={key}>
            <dt>{label(key)}</dt><dd>{value === null ? 'None recorded' :
              Array.isArray(value) ? value.join(', ') || 'None' : String(value)}</dd>
          </React.Fragment>)}
        </dl>
      </>;
    case 'data': {
      const { offset, total, rows, limit, columns } = result;
      const page = (start: number) => href + '?view=data&offset=' + start + '#table';
      return <>
        {(name === 'node' || name === 'link') && result.table === 'properties' &&
          <p>These {title} rows belong to the Directory’s saved graph. Open Schema to see what the {title} Component declares.</p>}
        {name === 'logic' && result.table === 'theory' &&
          <p>This provisional Theory groups submitted formulas. Its count includes formulas that have yet to be parsed or proved.</p>}
        <div className="page-controls">
          <strong>{rows.length ? 'Rows ' + (offset + 1) + '–' + (offset + rows.length) + ' of ' + total :
            total === 0 ? 'Saved table · 0 rows' : 'No rows at this offset'}</strong>
          <nav aria-label="Rows">
            {offset > 0 && <a href={page(offset >= total ? 0 : Math.max(0, offset - limit))}>{offset >= total ? 'First page' : '← Previous'}</a>}
            {offset + rows.length < total && <a href={page(offset + limit)}>Next →</a>}
          </nav>
        </div>
        <div className="rows" role="region" aria-label="Saved rows" tabIndex={0}>
          <table data-table={result.table}>
            <thead><tr>{columns.map(c => <th key={c.name}>{c.name}<code>{c.dtype}</code></th>)}</tr></thead>
            <tbody>{rows.map((row, i) => <tr key={i}>
              {row.map((value, j) => <td key={j} data-column={columns[j].name}>{value === null ? <i>null</i> : <code>{(columns[j].name === 'model_id' || (result.table === 'model_spec' && columns[j].name === 'id')) && value.startsWith('/schemas/')
                ? <a href={value}>{value}</a> : value === '' ? '""' : value}</code>}</td>)}
            </tr>)}</tbody>
          </table>
        </div>
        <p className="source">Saved table · Parquet</p>
      </>;
    }
  }
}
