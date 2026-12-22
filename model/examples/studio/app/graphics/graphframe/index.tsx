'use client';

import { useId, useState } from 'react';
import { initialScript, parseScript, type Program, type Result } from '@sdk/sdsl/graphframe';
import type { GraphFrameModel } from '@/model/graphframe';
import { H1 } from '@/runtime/ui';
import { FrameInspector } from '../dataframe/frame';
import { FrameWorkspace, inspectRows } from '../dataframe/workspace';

type Snapshot = Program['snapshot'];
const schema = [
  { name: 'source', dtype: 'i64' }, { name: 'type', dtype: 'str' }, { name: 'target', dtype: 'i64' },
] as const;
const palette = ['#2563eb', '#0f766e', '#b45309', '#7c3aed', '#be185d'];

function compile(script: string) {
  const program = parseScript(script);
  const { nodes, relationships } = program.snapshot;
  return { program, schema: [...schema], summary: nodes.length + ' nodes · ' + relationships.length + ' edges' };
}

function edges({ rows }: Result) {
  return rows.map(({ sourceNodeId, targetNodeId, relationshipType }) =>
    ({ source: sourceNodeId, target: targetNodeId, type: relationshipType }));
}

function table(result: Result, { snapshot, relationshipTypes }: Program) {
  return inspectRows(schema, edges(result), [
    'Build an inline GraphFrame from ' + result.nodeCount + ' nodes and ' + snapshot.relationships.length + ' directed edges.',
    !relationshipTypes.length || relationshipTypes.includes('*') ? 'Select all relationship types.'
      : 'Select relationship types ' + relationshipTypes.join(', ') + '.',
    'Stream ' + result.rows.length + ' relationships with original node IDs. Release the inline graph.',
  ]);
}

function Topology({ nodes, relationships, types }: Snapshot & { types: string[] }) {
  const id = useId();
  const [focus, setFocus] = useState<string>();
  const positions = new Map(nodes.map((node, i) => {
    const angle = 2 * Math.PI * i / nodes.length - Math.PI / 2;
    return [node, { x: 190 + Math.round(137 * Math.cos(angle)), y: 120 + Math.round(88 * Math.sin(angle)) }];
  }));
  const color = (type: string) => palette[types.indexOf(type) % palette.length];
  // Dense graphs and parallel arcs are more legible in the row inspector.
  const draw = nodes.length <= 12 && relationships.length <= 36 && nodes.every(n => n < 10000)
    && new Set(relationships.map(e => e.source + '/' + e.target)).size === relationships.length;
  if (!draw) return <p className="text-sm text-slate-600">Showing the topology as edge rows · {nodes.length} nodes · {relationships.length} edges</p>;
  return <div className="space-y-2">
    <div className="flex items-center justify-between text-sm">
      <h3 className="font-semibold">Directed graph</h3>
      <span className="text-xs text-slate-500">{nodes.length} nodes · {relationships.length} edges</span>
    </div>
    <svg viewBox="0 0 380 240" role="img" aria-label="Directed relationships by original node ID"
      className="max-h-64 w-full rounded-lg bg-slate-50">
      <defs>{palette.map((fill, i) => <marker key={fill} id={id + i} viewBox="0 0 10 10" refX="9" refY="5"
        markerWidth="5" markerHeight="5" orient="auto-start-reverse">
        <path d="M0 0 L10 5 L0 10 Z" fill={fill} />
      </marker>)}</defs>
      {relationships.map(({ source, target, type }, i) => {
        const a = positions.get(source)!;
        const b = positions.get(target)!;
        const dx = b.x - a.x, dy = b.y - a.y;
        const distance = Math.hypot(dx, dy) || 1;
        const x = dx / distance, y = dy / distance;
        const d = source === target
          ? `M${a.x + 10} ${a.y - 12} c32 -36 44 28 7 17`
          : `M${a.x + 16*x} ${a.y + 16*y} Q${(a.x+b.x)/2 - 12*y} ${(a.y+b.y)/2 + 12*x} ${b.x - 19*x} ${b.y - 19*y}`;
        return <path key={i} d={d} stroke={color(type)} strokeWidth="2.25" fill="none"
          opacity={focus && focus !== type ? 0.1 : 1} markerEnd={'url(#' + id + palette.indexOf(color(type)) + ')'}>
          <title>{`${source} → ${target} · ${type}`}</title>
        </path>;
      })}
      {nodes.map(node => {
        const { x, y } = positions.get(node)!;
        return <g key={node}>
          <circle cx={x} cy={y} r="16" fill="white" stroke="#334155" strokeWidth="1.5" />
          <text x={x} y={y + 4} textAnchor="middle" fontSize={node > 999 ? 10 : 12} fontWeight="600" fill="#0f172a">{node}</text>
        </g>;
      })}
    </svg>
    <div className="flex flex-wrap gap-2" aria-label="Highlight relationship type">
      {types.map(type => {
        const count = relationships.filter(e => e.type === type).length;
        return count > 0 && <button key={type} type="button" aria-pressed={focus === type}
          onClick={() => setFocus(focus === type ? undefined : type)}
          className="flex min-w-0 items-center gap-2 rounded-md border border-slate-200 px-2 py-1 text-xs hover:bg-slate-50 aria-pressed:bg-blue-50">
          <span className="size-2 shrink-0 rounded-full" style={{ backgroundColor: color(type) }} />
          <span className="break-all font-mono">{type}</span>{count}
        </button>;
      })}
    </div>
  </div>;
}

function graph({ snapshot }: Program, result?: Result) {
  const types = [...new Set(snapshot.relationships.map(e => e.type))];
  return <Topology nodes={snapshot.nodes} relationships={result ? edges(result) : snapshot.relationships} types={types} />;
}

export default function GraphFrame({ model }: { model: GraphFrameModel; route: string }) {
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <H1 className="text-3xl font-semibold md:text-3xl">GraphFrame</H1>
    <FrameWorkspace name="GraphFrame" language="GF" example={initialScript} model={model}
      compile={compile} table={table} report={graph}
      input={program => <div className="space-y-4">
        {graph(program)}
        <details>
          <summary className="cursor-pointer text-sm font-medium text-blue-700">Inspect input edges</summary>
          <div className="pt-3"><FrameInspector title="Input edges" frame={inspectRows(schema, program.snapshot.relationships)} /></div>
        </details>
      </div>}>
      <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
        <summary className="cursor-pointer font-medium text-slate-900">GF language reference</summary>
        <p className="mt-3">Use 1–256 unique nonnegative node IDs and up to 2,048 directed edges. Choose a legend entry to highlight a type.
          The Kernel builds a fresh graph for each collection. No graph is saved in the catalog.</p>
        <p className="mt-2">Try <code>stream_relationships(["EXTENDS"])</code> or <code>stream_relationships()</code> for all types.
          The selection preserves isolated nodes, direction and parallel edges.</p>
      </details>
    </FrameWorkspace>
  </main>;
}
