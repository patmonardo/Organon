import Link from 'next/link';
import { useState } from 'react';
import { TokenStrip, type TokenSpan } from '@sdk/graphics/text/token-strip';
import type { LogicFrameModel } from '@/controller/logicframe';
import { methodHref } from '@/data/pinakes/entries';
import { field, Json, message, primary, secondary } from '../operations';
import { useWidgetMonitor } from '../monitor/widgets';

const examples = [
  ['Repeated words', 'café, tea, café.'],
  ['Punctuation', 'What does Alder Paper Co. supply?'],
  ['Mixed scripts', 'Yoga · योग · λόγος'],
];
const card = 'min-w-0 space-y-4 rounded-xl border border-slate-200 bg-white p-5';
type Reply = Awaited<ReturnType<LogicFrameModel['tokenize']>>;

function Bytes({ token }: { token: TokenSpan }) {
  const points = Array.from(token.text);
  const encoder = new TextEncoder();
  let offset = token.start;
  return <section aria-label="Selected token bytes" className="min-w-0 space-y-3">
    <div className="flex flex-wrap items-baseline justify-between gap-2">
      <h3 className="text-base font-semibold">Inside the selected token</h3>
      <p className="text-slate-600">{points.length} Unicode code {points.length === 1 ? 'point' : 'points'} · {token.end - token.start} UTF-8 {token.end - token.start === 1 ? 'byte' : 'bytes'}</p>
    </div>
    <div className="flex max-h-64 flex-wrap gap-2 overflow-auto">
      {points.map(point => {
        const start = offset;
        const bytes = encoder.encode(point);
        offset += bytes.length;
        return <div key={start} className="min-w-20 rounded-lg bg-slate-900 px-3 py-2 text-center text-white">
          <span className="block font-serif text-2xl">{point}</span>
          <code className="text-xs text-slate-300">U+{point.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}</code>
          <div className="mt-1 flex justify-center gap-2 font-mono">
            {Array.from(bytes, (b, i) => <div key={i}>
              <div className="font-semibold text-teal-200">{b.toString(16).padStart(2, '0').toUpperCase()}</div>
              <div className="text-xs text-slate-300">{start + i}</div>
            </div>)}
          </div>
        </div>;
      })}
    </div>
    <p className="text-slate-600">Each card shows a code point, its hexadecimal bytes in teal and their positions in the original text.
      Positions start at zero. The end of a range is the first byte after the token.</p>
  </section>;
}

export function TokenInspector({ tokenize }: Pick<LogicFrameModel, 'tokenize'>) {
  const monitor = useWidgetMonitor('tokens');
  const [text, write] = useState(examples[0][1]);
  const [reply, show] = useState<Extract<Reply, { ok: true }>>();
  const [selected, select] = useState(0);
  const [error, fail] = useState('');
  const [busy, wait] = useState(false);
  function edit(value: string) {
    write(value);
    show(undefined);
    select(0);
    fail('');
  }
  async function run() {
    edit(text);
    wait(true);
    try {
      const result = await monitor.rpc('Tokenize', 'LogicFrameController.tokenize',
        'Request verified UTF-8 spans for the source text.', id => tokenize(text, id));
      if (!result.ok) throw result.error;
      show(result);
    } catch (e) { fail(message(e)); }
    finally { wait(false); }
  }
  const tokens = reply?.output.tokens;
  return <section aria-label="Token inspector" className="space-y-4 text-sm leading-6">
    <header>
      <h2 className="text-xl font-semibold">Where does each token begin and end?</h2>
      <p className="mt-1 text-slate-600">Run the Language Component on a short text. Compare the two occurrences of café.
        Why does each occupy five bytes?</p>
    </header>
    <fieldset className={card} disabled={busy}>
      <div className="flex flex-wrap gap-2">{examples.map(([label, sample]) =>
        <button key={label} type="button" className={secondary} aria-pressed={sample === text} onClick={() => edit(sample)}>{label}</button>)}</div>
      <label className="block font-medium">Source text
        <textarea dir="auto" className={field} rows={2} maxLength={4096} value={text} onChange={e => edit(e.target.value)} />
      </label>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <button type="button" className={primary} disabled={!text.length} onClick={run}>{busy ? 'Tokenizing…' : 'Tokenize'}</button>
        <Link prefetch={false} href={methodHref('logicframe.tokenize')} className="font-mono text-blue-700 hover:underline">logicframe.tokenize →</Link>
      </div>
    </fieldset>
    {error && <p role="alert" className="rounded-lg bg-amber-50 p-4 text-amber-950">{error}</p>}
    {reply && tokens && <div className={card}>
      <div className="flex flex-wrap justify-between gap-2">
        <h3 className="font-semibold">Select a token or use the arrow keys</h3>
        <span className="text-slate-600">{reply.source.port} · {reply.source.mode}</span>
      </div>
      {tokens.length ? <>
        <TokenStrip source={text} tokens={tokens} selected={selected} onSelect={i => {
          select(i);
          monitor.local('Select token', 'Occurrence ' + (i + 1) + ' · UTF-8 [' + tokens[i].start + ', ' + tokens[i].end + ')');
        }} />
        <Bytes token={tokens[selected]} />
      </> : <p role="status">No tokens. Whitespace separates tokens and still takes up bytes.</p>}
      <Json title="Inspect the Kernel response" value={reply.output} />
    </div>}
    <p className="text-slate-600">Studio checks every returned span against the source and computes the byte display locally.
      See how <Link className="text-blue-700 underline" href="/logicframe?study=suppliers">Supplier questions</Link> prepares these tokens for a grammar.</p>
  </section>;
}
