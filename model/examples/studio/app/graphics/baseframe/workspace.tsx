'use client';

import { Fragment, useState } from 'react';
import { conditionText, maxInlineHops, notation, parseScript, pathsForRow, schemaOf, type Comparison, type Path, type Program, type Result } from '@sdk/sdsl/baseframe';
import { initialScript } from '@sdk/sdsl/baseframe/script';
import type { BaseFrameModel } from '@/controller/baseframe';
import { FrameWorkspace, preview } from '../dataframe/workspace';
import { FrameInspector } from '../dataframe/frame';
import { Choices } from './choices';

function compile(script: string) {
  const program = parseScript(script);
  const n = program.path.links.length;
  return { program, schema: schemaOf(program), notation: notation(program),
    summary: n === 0 ? 'Node match' : n === 1 ? '1 hop' : n + ' hops' };
}

export function Walk({ program, ids }: { program: Program; ids?: Record<string, string> }) {
  const { path } = program;
  const long = ids && Object.values(ids).some(id => id.length > 18);
  function value(operand: Comparison['right']) {
    if (!ids || operand === null || typeof operand !== 'object') return JSON.stringify(operand);
    const columns = path.links.some(h => h.variable === operand.variable) ? program.links : program.nodes;
    const index = columns.find(c => c.name === 'id')!.values.findIndex(id => id === ids[operand.variable]);
    return JSON.stringify(columns.find(c => c.name === operand.property)!.values[index]);
  }
  function vertex({ variable, label, identity, properties }: Path['start']) {
    return <div className="grid shrink-0 justify-items-center gap-1">
      <span className="rounded-full border border-blue-200 bg-blue-50 px-3 py-1.5 font-mono font-semibold text-blue-900">
        {variable}{label && ':' + label}
      </span>
      {!long && (ids || identity) && <span className="font-mono text-slate-700">{ids?.[variable] ?? identity}</span>}
      {properties?.map(({ name, value }) => <span key={name} className="max-w-48 break-words font-mono text-teal-800">
        {name} = {JSON.stringify(value)}
      </span>)}
    </div>;
  }
  return <div className="space-y-2" aria-live="polite">
    <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-500">{ids ? 'Bound path' : 'Match pattern'}</h3>
    {path.where?.map((condition, i) => <div key={i} className="flex flex-wrap justify-between gap-1 rounded-lg bg-teal-50 px-3 py-2 font-mono text-xs text-teal-900 [overflow-wrap:anywhere]">
      <span>{i ? 'AND' : 'WHERE'} {conditionText(condition)}</span>
      {ids && <strong>{value(condition.left)} {condition.op} {value(condition.right)}</strong>}
    </div>)}
    {ids && program.returns.some(p => p.aggregate) && <dl className="space-y-1 rounded-lg bg-blue-50 px-3 py-2 text-xs text-blue-950">
      {program.returns.map(p => {
        const input = value(p);
        return <div key={p.alias} className="flex flex-wrap justify-between gap-1">
          <dt className="font-medium">{p.aggregate ? 'Count input' : 'Group key'} · {p.alias}</dt>
          <dd className="font-mono [overflow-wrap:anywhere]">{p.variable}.{p.property} = {input}
            {p.aggregate && (input === 'null' ? ' (skipped)' : ' (+1)')}</dd>
        </div>;
      })}
    </dl>}
    {Array.from({ length: Math.max(1, Math.ceil(path.links.length / 2)) }, (_, i) => i * 2).map(start =>
    <div key={start} className="flex items-start overflow-x-auto pb-1 text-xs">
      {vertex(start ? path.links[start - 1].target : path.start)}
      {path.links.slice(start, start + 2).map(({ variable, kind, target, direction }) =>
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
    </div>)}
    {long && <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 font-mono text-xs">
      {[path.start.variable, ...path.links.flatMap(link => [link.variable, link.target.variable])].map((variable, i) =>
        <Fragment key={i}>
          <dt className="font-semibold text-blue-900">{variable}</dt>
          <dd className="min-w-0 [overflow-wrap:anywhere]">{ids[variable]}</dd>
        </Fragment>)}
    </dl>}
  </div>;
}

export function PathTrace({ program, result, row }: { program: Program; result: Result; row: number }) {
  const paths = pathsForRow(result, row);
  const [index, select] = useState(0);
  return <div className="space-y-3">
    {Array.isArray(result.bindings[row]) && <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-2 text-sm">
      <span className="font-medium">{paths.length} contributing {paths.length === 1 ? 'path' : 'paths'}</span>
      {paths.length > 1 && <div role="group" aria-label="Contributing paths" className="flex flex-wrap gap-1">
        {paths.length <= 5 ? paths.map((_, i) => <button type="button" key={i} aria-pressed={i === index}
          onClick={() => select(i)} className="rounded-md border border-slate-200 bg-white px-3 py-1 text-xs font-medium aria-pressed:border-blue-700 aria-pressed:bg-blue-700 aria-pressed:text-white">
          Path {i + 1}
        </button>) : <select aria-label="Contributing path" value={index} onChange={event => select(Number(event.target.value))}
          className="rounded-md border-slate-300 py-1 text-sm">
          {paths.map((_, i) => <option value={i} key={i}>Path {i + 1}</option>)}
        </select>}
      </div>}
    </div>}
    <Walk program={program} ids={paths[index]} />
  </div>;
}

function Sources({ program }: { program: Program }) {
  const [source, setSource] = useState<'nodes' | 'links'>('nodes');
  return <div className="space-y-4">
    <Walk program={program} />
    {!!program.links.length && <Choices label="Graph source" value={source} select={setSource}
      options={{ nodes: 'Nodes', links: 'Links' }} />}
    <FrameInspector key={source} frame={preview({ columns: program[source] })}
      title={source === 'nodes' ? 'Source Nodes' : 'Source Links'} />
  </div>;
}

export function Workspace({ model }: { model: BaseFrameModel }) {
  return <FrameWorkspace name="BaseFrame" language="BF" example={initialScript} model={model}
    compile={compile} table={result => result.table} input={program => <Sources program={program} />}
    trace={(program, result, row) => <PathTrace key={row} program={program} result={result} row={row} />}>
    <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">BF language reference</summary>
      <div className="mt-3 space-y-2 leading-6">
        <p>Use <code>tbl_def</code> with DataFrame columns. Nodes require string <code>id</code> and <code>label</code>.
          Links require string <code>id</code>, <code>source</code>, <code>target</code> and <code>kind</code>.
          Additional columns can use <code>str</code>, <code>i64</code>, <code>f64</code> or <code>bool</code>.</p>
        <p>Declare a graph with <code>knowledge_graph(nodes, links)</code>. For a Node match alone use
          {' '}<code>knowledge_graph(nodes)</code> and <code>matching(node("t").with_label("Token"))</code>.</p>
        <p>Restrict a Node with <code>with_identity("t1")</code> or <code>with_property("form", "runs")</code>.
          Chain properties to require all values. Use <code>null</code> to match a missing value in an existing column.
          Walk with <code>incoming</code> or
          {' '}<code>outgoing</code> and optionally <code>with_type</code>. Repeat a Node variable to require the same identity.
          Each Link can occur only once per path.</p>
        <p>Filter matched paths with <code>const shared = gql_where(path, gql_col("a", "name").eq(gql_col("b", "name")))</code>.
          Pass the filtered path to <code>gql_return</code>. Use <code>eq, ne</code> or numeric <code>lt, le, gt, ge</code>.
          Multiple comparisons must all hold.</p>
        <p>Finish with <code>gql_return</code> and named projections such as <code>gql_col("t", "form").alias("token")</code>.
          GQL shows the pattern as text. Select a result row to see its bound identities.</p>
        <p>In <code>gql_return</code>, pair a grouping key with <code>gql_col("r", "id").count().alias("links")</code>
          {' '}to count non-null Link ids in each group.</p>
        <p>Use <code>gql_return_distinct</code> to group identical output rows. Sort a named result with
          {' '}<code>const ranked = order_by(result, asc("plugin"), desc("method"))</code> and take the first rows with <code>limit(ranked, 3)</code>.</p>
        <p>Inline tables accept up to 1,000 rows and 32 columns. Use up to {maxInlineHops} directed hops. The Kernel checks a budget of 1,000 candidate paths at each hop.</p>
      </div>
    </details>
  </FrameWorkspace>;
}
