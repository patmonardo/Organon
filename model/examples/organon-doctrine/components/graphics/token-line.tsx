import { useId, useState } from 'react';
import type { Analysis } from '@data/schema/nlp';

type Document = Analysis['documents'][number];

// Kernel spans are half-open UTF-8 byte ranges. JS string indices count UTF-16 units.
function Source({ text, span }: { text: string; span?: Document['tokens'][number] }) {
  if (!span) return text;
  const bytes = new TextEncoder().encode(text);
  const decoder = new TextDecoder('utf-8', { ignoreBOM: true });
  return <>{decoder.decode(bytes.subarray(0, span.start))}
    <mark>{decoder.decode(bytes.subarray(span.start, span.end))}</mark>
    {decoder.decode(bytes.subarray(span.end))}</>;
}

export function TokenLine({ doc }: { doc: Document }) {
  const name = useId();
  const [index, select] = useState<number>();
  const selected = index === undefined ? undefined : doc.tokens[index];
  return <div>
    <p className="source-text"><Source text={doc.text} span={selected} /></p>
    <div className="tokens" role="radiogroup" aria-label={'Tokens in ' + doc.id}
      onKeyDown={e => { if (e.key === 'Escape') select(undefined); }}>
      {doc.tokens.map((t, i) => <label key={t.start} data-match={t.matched}
        title={`UTF-8 bytes [${t.start}, ${t.end})`}>
        <input className="sr-only" type="radio" name={name} checked={i === index} onChange={() => select(i)} />
        <bdi>{t.text}</bdi>{t.matched && <span className="sr-only"> (match)</span>}
      </label>)}
    </div>
    <div aria-live="polite">
      {selected && <div className="span-note">
        UTF-8 bytes [{selected.start}, {selected.end})
        <button type="button" onClick={() => select(undefined)}>Clear</button>
      </div>}
    </div>
  </div>;
}
