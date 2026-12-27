import { resolve } from 'node:path';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { inspectInference } from '../../../../../logic/src/relative/inference';
import { readHegel, selectStudy, type InferenceStudy } from '../../../../../reality/src/logos/hegel-logic/inference';
import { chapterRoot, type LogicStudy } from '../data/pinakes/logic';
import { logicStudy } from '../data/pinakes/workbooks';
import { localHost } from '../server/monitor';

const root = () => resolve(/* turbopackIgnore: true */ process.cwd(), '../../..');
const corpus = () => readHegel(resolve(/* turbopackIgnore: true */ root(), chapterRoot));
export type LogicData = LogicStudy | { editor: 'sdsl' } | { inference: InferenceStudy };

export class LogicModel {
  static async inference(host: string | null, id: string, without?: string) {
    if (!localHost(host)) return null;
    const { entries, relations, sources } = await corpus();
    const entry = entries.find(e => e.id === id);
    if (!entry || (without !== undefined && !entry.claims.some(c => c.id === without))) return null;
    return inspectInference(entry, relations, sources.get(entry.range.file)!, without);
  }

  static async load({ host, query }: PluginRequest): Promise<LogicData> {
    if (!localHost(host)) return { repository: null, error: 'Open this study from the local Studio checkout.' };
    if (query.view === 'sdsl') return { editor: 'sdsl' };
    try {
      if (typeof query.study === 'string') {
        const inference = selectStudy(await corpus(), query.study);
        return inference ? { inference } : { repository: null, error: 'Unknown Hegel Workbook.' };
      }
      return await logicStudy(root(), typeof query.form === 'string' ? query.form : undefined,
        typeof query.relation === 'string' ? query.relation : undefined);
    } catch (error) {
      return { repository: null, error: error instanceof SyntaxError ? error.message : 'The Hegel Workbooks are unavailable in this checkout.' };
    }
  }
}
