import { GdsBaseFrameCollectSchema, invokeKernelModel, type KernelPort } from '@organon/logic';
import type { AgentResult } from '../sdsl/agent-operation';
import { type Program, Result, schemaOf } from '../sdsl/baseframe';
import type { Column } from '../sdsl/dataframe';

function source(columns: Column[]) {
  const fields = new Map(columns.map(c => [c.name, c.values]));
  const rows = new Map(fields.get('id')?.map((id, index) => [id, index]));
  return (id: string, property: string) => {
    const index = rows.get(id);
    if (index === undefined) throw new Error('Unknown bound identity ' + id);
    return fields.get(property)?.[index];
  };
}

// Verify the returned columns and walk against the same source tables shown in Studio.
function verify(program: Program, { table, bindings }: Result) {
  const fields = schemaOf(program);
  if (fields.length !== table.columns.length ||
      fields.some((f, i) => f.name !== table.columns[i].name || f.dtype !== table.columns[i].dtype)) {
    throw new Error('BaseFrame differs from the declared projection');
  }
  const node = source(program.nodes);
  const link = source(program.links);
  const edges = new Set(program.path.links.map(h => h.variable));
  const vertices = [program.path.start, ...program.path.links.map(h => h.target)];
  const variables = new Set([...edges, ...vertices.map(v => v.variable)]);
  bindings.forEach((ids, i) => {
    if (Object.keys(ids).length !== variables.size || [...variables].some(v => !Object.prototype.hasOwnProperty.call(ids, v))) {
      throw new Error('Unexpected graph bindings');
    }
    for (const v of vertices) {
      const id = ids[v.variable];
      const label = node(id, 'label');
      if ((v.identity && v.identity !== id) || (v.label && label !== v.label)) throw new Error('Invalid Node binding');
    }
    const used = new Set<string>();
    program.path.links.forEach((hop, j) => {
      const id = ids[hop.variable];
      const from = ids[vertices[j].variable];
      const to = ids[hop.target.variable];
      const out = hop.direction === 'outgoing';
      if (used.has(id) || link(id, 'source') !== (out ? from : to) || link(id, 'target') !== (out ? to : from)
        || (hop.kind && link(id, 'kind') !== hop.kind)) throw new Error('Invalid Link binding');
      used.add(id);
    });
    for (const { variable, property, alias } of program.returns) {
      const value = (edges.has(variable) ? link : node)(ids[variable], property);
      if (table.rows[i][alias] !== value) throw new Error('Projection differs from binding for ' + alias);
    }
  });
}

export async function collectBaseFrame(port: KernelPort, scope: { user: { username: string }; databaseId: string },
  program: Program): Promise<AgentResult<Result>> {
  const call = GdsBaseFrameCollectSchema.parse({ ...scope, facade: 'collections', op: 'baseframeCollect', program });
  const source = { port: port.name, mode: port.mode ?? 'unknown' };
  const reply = await invokeKernelModel(port, call);
  if (!reply.ok) return { source, ok: false, error: reply.error };
  const output = Result.parse(reply.output);
  verify(call.program, output);
  return { source, ok: true, output };
}
