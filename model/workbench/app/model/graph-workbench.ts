import { z } from 'zod';
import { createFormService, invokeKernelModel, type GdsFormProgram, type KernelRunResult } from '@organon/logic';
import { applicationScope, connectApplicationServer } from './application-rest';
import { referrals } from '@data/referrals';
import { graphList, sampleName } from '@data/schema/algorithms';

type Port = ReturnType<typeof connectApplicationServer>;
const failure = z.object({ message: z.string() });

// Identities and catalogs are selected by the host, never by a browser request.
const sample = { user: { username: 'workbench' }, databaseId: 'algorithm-sample' };

export function isWorkbenchHost(host: string | null) {
  return host !== null && /^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host);
}

export class GraphWorkbench {
  private readonly scope = applicationScope();

  constructor(private readonly port: Port = connectApplicationServer()) {}

  protected async call(input: { facade: string; op: string }, example = false) {
    const result = await invokeKernelModel(this.port, { ...input, ...(example ? sample : this.scope) });
    return this.output(result);
  }

  // Each reflective Component selects the evidence it needs from the same Form service.
  protected async runForm(
    op: 'preview' | 'evaluate', input: { graphName: string; program: GdsFormProgram }, example: boolean,
  ) {
    const form = createFormService(this.port);
    return this.output(await form[op]({ ...input, ...(example ? sample : this.scope) }));
  }

  private output(result: KernelRunResult) {
    if (!result.ok) {
      const error = failure.safeParse(result.error);
      throw new Error(error.success ? error.data.message : 'The Kernel refused this request.');
    }
    return result.output;
  }

  async graphs() {
    const graphs = graphList.parse(await this.call({ facade: 'graph_store_catalog', op: 'listGraphs' }));
    return graphs.entries;
  }

  protected async prepareExample(graphName: string = sampleName, snapshot = referrals) {
    const graph = { graphName };
    const found = await this.call({ ...graph, facade: 'graph_store_catalog', op: 'graphExists' }, true);
    if (!z.object({ exists: z.boolean() }).parse(found).exists) {
      const put = { ...graph, facade: 'graph_store', op: 'put', snapshot };
      await this.call(put, true);
    }
  }
}
