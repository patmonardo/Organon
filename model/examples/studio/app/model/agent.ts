import { resolve } from 'node:path';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { readKosa } from '../../../../../reality/src/logos/kosa-logic/workbooks/graph';
import { workbook, type Workbook } from '../data/agent/kosa';
import { localHost } from '../server/monitor';

function corpus() {
  return readKosa(resolve(/* turbopackIgnore: true */ process.cwd(), '../../..'));
}

export class AgentModel {
  static async claim(host: string | null, id: string) {
    if (!localHost(host)) return null;
    const { graph } = await corpus();
    const node = graph.nodes.find(n => n.id === id);
    return node?.type === 'claim' ? node : null;
  }

  static async load({ host, query }: PluginRequest): Promise<Workbook | { error: string }> {
    if (!localHost(host)) return { error: 'Open Agent from the local Studio checkout.' };
    const selection = query.claim ?? query.topic ?? query.verse ?? '1.01';
    try {
      return workbook(await corpus(), typeof selection === 'string' ? selection : '',
        typeof query.passage === 'string' ? query.passage : '');
    } catch (error) {
      console.error('Kośa Workbook validation failed', error);
      return { error: 'Could not verify the Kośa readings. Check the Workbook and study citations in the server log.' };
    }
  }
}

export type AgentData = Awaited<ReturnType<typeof AgentModel.load>>;
