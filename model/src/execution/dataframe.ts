import { GdsDataFrameCollectSchema, invokeKernelModel, type KernelPort } from '@organon/logic';
import { type Program, Result, schemaOf } from '../sdsl/dataframe';
import type { AgentResult } from '../sdsl/agent-operation';

type Scope = { user: { username: string }; databaseId: string };

export async function collectFrame(port: KernelPort, scope: Scope, program: Program): Promise<AgentResult<Result>> {
  const call = GdsDataFrameCollectSchema.parse({ ...scope, facade: 'collections', op: 'dataframeCollect', program });
  const input = call.program;
  const source = { port: port.name, mode: port.mode ?? 'unknown' };
  const reply = await invokeKernelModel(port, call);
  if (!reply.ok) return { source, ok: false, error: reply.error };
  const output = Result.parse(reply.output);
  const schema = schemaOf(input);
  if (output.rows.length > input.columns[0].values.length || schema.length !== output.columns.length ||
      schema.some(({ name, dtype }, i) => name !== output.columns[i].name || dtype !== output.columns[i].dtype)) {
    throw new Error('Collected DataFrame differs from the declared projection');
  }
  return { source, ok: true, output };
}
