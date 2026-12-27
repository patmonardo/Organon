'use client';

import { Topology } from './topology';
import { Collect, initialScript, parseScript, type Program, type Result } from '@sdk/sdsl/graphframe';
import type { GraphFrameData } from '@/model/graphframe';
import { H1 } from '@/runtime/ui';
import { FrameInspector } from '../dataframe/frame';
import { FrameWorkspace, inspectRows } from '../dataframe/workspace';

export type GraphFrameInput = GraphFrameData & typeof import('@/(controller)/graphframe/actions');

const schema = [
  { name: 'source', dtype: 'i64' }, { name: 'type', dtype: 'str' }, { name: 'target', dtype: 'i64' },
] as const;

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

function graph({ snapshot }: Program, result?: Result) {
  const types = [...new Set(snapshot.relationships.map(e => e.type))];
  return <Topology nodes={snapshot.nodes} relationships={result ? edges(result) : snapshot.relationships} types={types} />;
}

export default function GraphFrame({ model }: { model: GraphFrameInput; route: string }) {
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <H1 className="text-3xl font-semibold md:text-3xl">GraphFrame</H1>
    <FrameWorkspace operation={Collect.call.shape.op.value} name="GraphFrame" language="GF" example={initialScript} model={model}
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
