import { GdsMetaFrameCollectSchema, invokeKernelModel, type KernelPort } from '@organon/logic';
import type { AgentResult } from '../sdsl/agent-operation';
import { type Program, Result, schemaOf } from '../sdsl/metaframe';

function verify(program: Program, { admitted, refused, table }: Result) {
  const remaining = new Set(program.features.map(f => f.name));
  for (const key of [...admitted, ...refused.map(r => r.feature)]) {
    if (!remaining.delete(key)) throw new Error('Unexpected admission record for ' + key);
  }
  if (remaining.size) throw new Error('Incomplete MetaFrame admission record');
  const { project, select_where } = program.plan;
  if (refused.some(r => r.feature === select_where || project.includes(r.feature))) {
    throw new Error('Plan used a refused Feature');
  }
  const fields = schemaOf(program);
  const count = program.columns[0].values.length;
  if (fields.length !== table.columns.length || table.rows.length > count || (!select_where && table.rows.length !== count)
    || fields.some((f, i) => f.name !== table.columns[i].name || f.dtype !== table.columns[i].dtype)) {
    throw new Error('MetaFrame appearance differs from the Plan');
  }
}

export async function collectMetaFrame(port: KernelPort, scope: { user: { username: string }; databaseId: string },
  program: Program): Promise<AgentResult<Result>> {
  const call = GdsMetaFrameCollectSchema.parse({ ...scope, facade: 'collections', op: 'metaframeCollect', program });
  const source = { port: port.name, mode: port.mode ?? 'unknown' };
  const reply = await invokeKernelModel(port, call);
  if (!reply.ok) return { source, ok: false, error: reply.error };
  const output = Result.parse(reply.output);
  verify(call.program, output);
  return { source, ok: true, output };
}
