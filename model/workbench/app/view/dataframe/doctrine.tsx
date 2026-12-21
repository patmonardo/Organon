'use client';

import { useState } from 'react';
import type { DoctrineStudies } from '@data/schema/dataframe';
import { FrameTable } from './frame';

export const titles = ['042 · Types', '043 · Clock', '044 · Predicates', '045 · Scope', '046 · Windows'];
type View = [string, string, Record<string, string | number | boolean | null>[]];
type Study = [string, string, string, View, View];

function lessons({ types, clock, predicates, scope, windows }: DoctrineStudies): Study[] {
  return [
    ['types', 'Can a schema tell us which roll costs more?',
      'Equal quantities conceal swapped prices. In the catalog, compare the fixed pair with the variable list.',
      ['Orders', 'arr_ns(col("counts")).dot(&prices)', types.orders],
      ['Catalog', 'CollectionsSchema::project_types(&schema)', types.fields]],
    ['clock', 'Did the event happen after the trigger?',
      'Follow the second reading. Scaling first loses half a nanosecond. Which two inputs became null?',
      ['Elapsed time', '(col("tick") - col("origin")) * col("ns_per_tick")',
        clock.rows.map(({ raw, scale_first_ns, subtract_first_ns }) => ({ raw, scale_first_ns, subtract_first_ns }))],
      ['Missing or rejected', 'col("raw").is_not_null().and(col("tick").is_null())',
        clock.rows.map(({ raw, missing, rejected }) => ({ raw, missing, rejected }))]],
    ['predicates', 'Which events remain undecided?',
      'Watch event 3. A positive report settles OR while AND still needs the second detector.',
      ['Require both', 'expr!(a && b)', predicates.rows.map(({ event, a, b, both }) => ({ event, a, b, both }))],
      ['Accept either', 'expr!(a || b)', predicates.rows.map(({ event, a, b, either }) => ({ event, a, b, either }))]],
    ['scope', 'Can the witness change?',
      'In split, each event has a witness. Neither detector covers the entire run. Compare the idle run with the gap.',
      ['Event reports', 'any_horizontal([col("a"), col("b")])?', scope.readings],
      ['Run judgments', 'covered.filter(col("eligible")).all(false)', scope.runs]],
    ['windows', 'How does the run return to the event?',
      'Find the red mean, then follow it to event 102. Its predecessor by clock time is 101, even though 101 arrived later.',
      ['GroupBy', 'input.lazy().group_by(vec![col("run")], true).agg(vec![col("signal").mean()])',
        Object.entries(windows.groups).map(([run, group]) => ({ run, ...group }))],
      ['Window', 'col("signal").mean().over([col("run")])?', windows.window_rows]],
  ];
}

export function DoctrineLesson({ data, lesson }: { data: DoctrineStudies; lesson: number }) {
  const [second, setSecond] = useState(false);
  const [[row, column], select] = useState([0, 0]);
  const [command, question, finding, left, right] = lessons(data)[lesson];
  const [label, code, rows] = second ? right : left;
  const columns = Object.keys(rows[0]).map(name => ({ name, dtype: '' }));
  const field = columns[column].name;
  return <section className="min-w-0 space-y-4">
    <div className="rounded-2xl bg-slate-950 p-5 text-white sm:p-6">
      <p className="text-xs font-semibold uppercase tracking-widest text-teal-300">Doctrine · Recorded Rust results</p>
      <h2 className="my-3 text-2xl font-medium">{question}</h2>
      <div className="flex flex-wrap gap-2" role="group" aria-label="Study views">
        {[left, right].map(([name], i) => <button type="button" key={name} aria-pressed={label === name}
          className="rounded-lg bg-slate-800 px-3 py-2 text-sm hover:bg-slate-700 aria-pressed:bg-teal-300 aria-pressed:text-slate-950"
          onClick={() => { setSecond(i === 1); select([0, 0]); }}>{name}</button>)}
      </div>
      <p className="mt-4 text-sm text-slate-200">{finding}</p>
    </div>
    <div className="rounded-xl border border-slate-200 p-4">
      <h3 className="mb-3 font-semibold">{label} · {rows.length} rows</h3>
      <FrameTable label={question} columns={columns} rows={rows} index={row} column={column}
        select={(i, j) => select([i, j])} />
      <p className="mt-3 text-sm text-blue-800" aria-live="polite">Row {row + 1} · {field} = {String(rows[row][field])}</p>
    </div>
    <div className="grid gap-3 md:grid-cols-2">
      {[[lesson === 0 && second ? 'Catalog · Projection' : 'RustScript · Expression', code],
        ['Replay from the repository root', 'bash gds/Doctrine/workbench.sh run ' + command]].map(([title, snippet]) =>
        <div key={title} className="min-w-0 rounded-xl bg-slate-100 p-4">
          <h3 className="mb-2 text-sm font-semibold">{title}</h3>
          <code className="break-words text-sm">{snippet}</code>
        </div>)}
    </div>
  </section>;
}
