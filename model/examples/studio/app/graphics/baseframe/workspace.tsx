'use client';

import { Fragment, useState } from 'react';
import { notation, parseScript, schemaOf, type Path, type Program } from '@sdk/sdsl/baseframe';
import { initialScript } from '@sdk/sdsl/baseframe/script';
import type { BaseFrameModel } from '@/controller/baseframe';
import { FrameWorkspace, preview } from '../dataframe/workspace';
import { FrameInspector } from '../dataframe/frame';
import { Choices } from './choices';

function compile(script: string) {
  const program = parseScript(script);
  const n = program.path.links.length;
  return { program, schema: schemaOf(program), notation: notation(program),
    summary: n === 0 ? 'Node match' : n === 1 ? '1 hop' : '2 hops' };
}

export function Walk({ path, ids }: { path: Path; ids?: Record<string, string> }) {
  const long = ids && Object.values(ids).some(id => id.length > 18);
  function vertex({ variable, label, identity }: Path['start']) {
    return <div className="grid shrink-0 justify-items-center gap-1">
      <span className="rounded-full border border-blue-200 bg-blue-50 px-3 py-1.5 font-mono font-semibold text-blue-900">
        {variable}{label && ':' + label}
      </span>
      {!long && (ids || identity) && <span className="font-mono text-slate-700">{ids?.[variable] ?? identity}</span>}
    </div>;
  }
  return <div className="space-y-2" aria-live="polite">
    <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-500">{ids ? 'Bound path' : 'Match pattern'}</h3>
    <div className="flex items-start overflow-x-auto pb-1 text-xs">
      {vertex(path.start)}
      {path.links.map(({ variable, kind, target, direction }) =>
        <Fragment key={variable}>
          <div className="grid min-w-20 shrink-0 grow justify-items-center gap-1 font-mono text-teal-800">
            <span className="px-2">{variable}{kind && ':' + kind}</span>
            <span className="flex w-full items-center leading-3">
              {direction === 'incoming' && '◀'}<span className="h-px flex-1 bg-teal-700" />{direction === 'outgoing' && '▶'}
            </span>
            {ids && !long && <span>{ids[variable]}</span>}
          </div>
          {vertex(target)}
        </Fragment>)}
    </div>
    {long && <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 font-mono text-xs">
      {[path.start.variable, ...path.links.flatMap(link => [link.variable, link.target.variable])].map((variable, i) =>
        <Fragment key={i}>
          <dt className="font-semibold text-blue-900">{variable}</dt>
          <dd className="min-w-0 [overflow-wrap:anywhere]">{ids[variable]}</dd>
        </Fragment>)}
    </dl>}
  </div>;
}

function Sources({ program }: { program: Program }) {
  const [source, setSource] = useState<'nodes' | 'links'>('nodes');
  return <div className="space-y-4">
    <Walk path={program.path} />
    {!!program.links.length && <Choices label="Graph source" value={source} select={setSource}
      options={{ nodes: 'Nodes', links: 'Links' }} />}
    <FrameInspector key={source} frame={preview({ columns: program[source] })}
      title={source === 'nodes' ? 'Source Nodes' : 'Source Links'} />
  </div>;
}

export function Workspace({ model }: { model: BaseFrameModel }) {
  return <FrameWorkspace name="BaseFrame" language="BF" example={initialScript} model={model}
    compile={compile} table={result => result.table} input={program => <Sources program={program} />}
    trace={(program, result, row) => <Walk path={program.path} ids={result.bindings[row]} />}>
    <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">BF language reference</summary>
      <div className="mt-3 space-y-2 leading-6">
        <p>Use <code>tbl_def</code> with DataFrame columns. Nodes require string <code>id</code> and <code>label</code>.
          Links require string <code>id</code>, <code>source</code>, <code>target</code> and <code>kind</code>.
          Additional columns can use <code>str</code>, <code>i64</code>, <code>f64</code> or <code>bool</code>.</p>
        <p>Declare a graph with <code>knowledge_graph(nodes, links)</code>. For a Node match alone use
          {' '}<code>knowledge_graph(nodes)</code> and <code>matching(node("t").with_label("Token"))</code>.</p>
        <p>Use <code>with_identity("t1")</code> to restrict a Node. Walk with <code>incoming</code> or
          {' '}<code>outgoing</code> and optionally <code>with_type</code>. Repeat a Node variable to require the same identity.
          Each Link can occur only once per path.</p>
        <p>Finish with <code>gql_return</code> and named projections such as <code>gql_col("t", "form").alias("token")</code>.
          GQL shows the pattern as text. Select a result row to see its bound identities.</p>
        <p>Inline tables accept up to 1,000 rows and 32 columns. Two-hop queries accept up to 31 Links.</p>
      </div>
    </details>
  </FrameWorkspace>;
}
