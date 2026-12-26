import { useState } from 'react';
import type { AgentBook } from '@/model/agent';
import type { Passage } from '@/data/agent/kosa';
import { examine, reviewMethod, type Task } from '../../../../../../reality/src/logos/kosa-logic/workbooks/loka-3.27/inquiry';

type Inquiry = NonNullable<AgentBook['inquiry']>;
type Trial = Awaited<ReturnType<typeof reviewMethod>>;
const card = 'space-y-4 rounded-xl border border-slate-200 bg-white p-4 sm:p-5';
const caption = 'text-xs font-semibold uppercase tracking-widest text-teal-800';
const action = 'text-sm font-semibold text-blue-700 hover:underline';
const names: Record<string, string> = {
  cognition: 'Discriminative Cognition', name_form: 'Name-and-Form', aging_death: 'Aging-and-Death',
};
const label = (key: string) => names[key] ?? key[0].toUpperCase() + key.slice(1);
const display = (pair: string) => pair.split(' → ').map(label).join(' → ');

function Judgment({ study, task, from, to, reason, setReason }: {
  study: Inquiry; task: Task; from: string; to: string; reason: string; setReason: (value: string) => void;
}) {
  const [result, setResult] = useState<Trial>();
  const [error, setError] = useState('');
  const attribute = task === 'attribute';
  async function run() {
    setError('');
    try {
      setResult(await reviewMethod(study, task, from, to, reason.trim() || undefined));
    } catch {
      setError('The Agent could not verify the review. Check the method and evidence.');
    }
  }
  const first = result?.first.output;
  const output = result?.second.output;
  return <section className={card}>
    <h3 className={caption}>3 · Judge the method</h3>
    <p className="text-base font-semibold">{attribute
      ? 'Can we cite every pair that fits the rule?'
      : 'Should we discard pairs that the commentary leaves open?'}</p>
    <label className="block text-slate-700">Your reason for {attribute ? 'using the named examples' : 'keeping the candidates'} (optional)
      <textarea rows={2} value={reason} onChange={e => { setReason(e.target.value); setResult(undefined); }}
        className="mt-1 w-full rounded-lg border-slate-300 text-sm" placeholder="Leave blank to replay the worked judgment."/>
    </label>
    <button onClick={run} className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800">
      {attribute ? 'Check the named examples' : 'Keep the candidates'}
    </button>
    {error && <p role="alert">{error}</p>}
    {result && Array.isArray(first) && Array.isArray(output) && <div className="space-y-3 border-t border-slate-200 pt-4">
      <p className={caption}>{reason.trim() ? 'Reader’s rationale' : 'Worked example'} · Hypothesis</p>
      <p className="font-medium">{result.view.claim.statement}</p>
      <p className="whitespace-pre-wrap">{result.view.justification.rationale}</p>
      <div role="status" className="rounded-lg bg-teal-50 p-4 text-teal-950">
        <p className="font-semibold">Second turn · {output.length} {attribute ? 'named pairs' : 'candidates'}</p>
        <p>{display(result.test.selected)} {output.includes(result.test.selected) ? 'is included' : 'is outside this result'}.</p>
      </div>
      <details>
        <summary className="cursor-pointer font-semibold">Inspect the two turns</summary>
        <p className="my-2 font-mono text-xs">{result.view.claim.context.action} ({first.length}) → {result.method} ({output.length})</p>
        <div className="max-h-64 overflow-auto rounded-lg border border-slate-200">
          <table className="w-full text-left text-xs">
            <thead className="sticky top-0 bg-slate-100"><tr>
              <th className="p-2">First turn</th><th>Evidence</th><th>Second turn</th>
            </tr></thead>
            <tbody>{first.map(p => <tr key={p} className={p === result.test.selected ? 'bg-blue-50 font-bold' : 'border-t border-slate-100'}>
              <td className="p-2">{display(p)}</td><td>{study.named.includes(p) ? 'Named' : 'Candidate only'}</td>
              <td>{output.includes(p) ? 'Kept' : 'Set aside'}</td>
            </tr>)}</tbody>
          </table>
        </div>
      </details>
      <a className={action} download="loka-3.27-review.json"
        href={'data:application/json;charset=utf-8,' + encodeURIComponent(JSON.stringify({ ...result, citations: study.citations }, null, 2))}>Download judgment and both turns</a>
      <p className="text-xs text-slate-600">Reasons stay here until you leave this verse. Download to keep a copy. The Workbook stays unchanged.</p>
    </div>}
  </section>;
}

export function TransitionStudy({ study, open }: {
  study: Inquiry; open: (p: Passage) => void;
}) {
  const [task, setTask] = useState<Task>('attribute');
  const [from, setFrom] = useState('craving');
  const [to, setTo] = useState('formations');
  const test = examine(study, from, to);
  const { rule, examples } = study.citations;
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const key = task + '/' + test.selected;
  const attribute = task === 'attribute';
  function member(title: string, value: string, change: (next: string) => void) {
    return <label className="min-w-0 flex-1 font-medium text-slate-600">{title}
      <select value={value} onChange={e => change(e.target.value)}
        className="mt-1 block w-full rounded-lg border-slate-300 text-sm font-semibold text-slate-900">
        {study.members.map(([name]) => <option key={name} value={name}>{label(name)}</option>)}
      </select>
    </label>;
  }
  return <div className="space-y-4 text-sm leading-6">
    <section className={card}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className={caption}>1 · Ask a question</h3>
        <div className="flex gap-1 rounded-lg bg-slate-100 p-1">
          {(['attribute', 'explore'] as const).map(t => <button key={t} aria-pressed={task === t} onClick={() => setTask(t)}
            className="rounded-md px-3 py-1 font-semibold text-slate-600 aria-pressed:bg-white aria-pressed:text-blue-800 aria-pressed:shadow-sm">
            {t === 'attribute' ? 'Attribution' : 'Exploration'}
          </button>)}
        </div>
      </div>
      <p className="font-serif text-xl leading-7">{attribute ? 'Does the Bhāṣya name' : 'Does the rule permit'} {display(test.selected)}?</p>
      <div className="flex items-end gap-2">
        {member('From', from, setFrom)}<span className="pb-2 text-lg text-slate-500">→</span>{member('To', to, setTo)}
      </div>
      <div className="flex flex-wrap gap-x-4 gap-y-1">
        {['craving', 'ignorance'].map(name => <button key={name} className={action}
          onClick={() => { setFrom(name); setTo('formations'); }}>{label(name)} → Formations</button>)}
      </div>
    </section>
    <section className={card}>
      <h3 className={caption}>2 · Compare rule and evidence</h3>
      <div className="grid gap-3 sm:grid-cols-2" aria-live="polite">
        <div className="rounded-lg bg-slate-100 p-3">
          <p className="font-semibold">{test.allowed ? 'Kinds fit' : 'Outside the rule'}</p>
          <p>{display(test.kinds)}</p>
          <button className={action} onClick={() => open({ study: 'kārikā', start: rule.start, end: rule.end })}>Kārikā · L{rule.start}–{rule.end} →</button>
        </div>
        <div className={'rounded-lg p-3 ' + (test.named ? 'bg-teal-50 text-teal-950' : 'bg-amber-50 text-amber-950')}>
          <p className="font-semibold">{test.named ? 'Named in the selection' : 'Unwitnessed in this selection'}</p>
          <p>{test.named ? 'The passage names this pair.' : 'Absence leaves the question of possibility open.'}</p>
          <button className={action} onClick={() => open({ study: 'bhāṣya', start: examples.start, end: examples.end })}>Bhāṣya · L{examples.start}–{examples.end} →</button>
        </div>
      </div>
      <blockquote className="border-l-2 border-teal-500 pl-4 font-serif text-base leading-7">
        {examples.excerpt.split(/(\b[A-Z][a-z]+(?:-and-[A-Z][a-z]+)?(?: Cognition)?\b)/g).map((s, i) =>
          s === label(from) || s === label(to) ? <mark key={i} className="bg-amber-100">{s}</mark> : s)}
      </blockquote>
      <p className="text-slate-600">Grouping the {study.members.length} members in these examples by kind gives <b>{study.candidates.length} candidates</b>.
        The Workbook selects <b>{study.named.length} named pairs</b> from the passage. The other {study.candidates.length - study.named.length} need separate evidence.</p>
    </section>
    <Judgment key={key} study={study} task={task} from={from} to={to}
      reason={drafts[key] ?? ''} setReason={value => setDrafts(d => ({ ...d, [key]: value }))}/>
  </div>;
}
