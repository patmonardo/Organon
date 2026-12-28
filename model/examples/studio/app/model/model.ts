import { resolve } from 'node:path';
import { readKant } from '../../../../../reality/src/logos/kant-logic/workbooks';
import { kantStudy } from '../data/model/kant';
import { localHost } from '../server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Inspection } from '../../model';
import { registry } from '../data/directory';
import { mvcSources, summaries } from '../data/directory/code-map';
import { checkout, locate } from '../server/source';

export class ModelerModel {
  static async inspect(host: string | null, id: string): Promise<Inspection | null> {
    const plugin = registry.find(p => p.id === id);
    if (!plugin) return null;
    const { repo } = await checkout(host);
    const mvc = await Promise.all(mvcSources(plugin.id).map(async ({ role, file }) => {
      const source = await repo?.read(file) ?? null;
      const declaration = source?.match(/^export class (\w+)/m);
      const location = locate(source, declaration?.[0] ?? 'export class ');
      return { role, file, symbol: declaration?.[1] ?? null,
        line: location?.line ?? null, generated: location?.generated ?? null };
    }));
    return {
      id: plugin.id, name: plugin.name, kind: plugin.kind, href: plugin.href, summary: summaries[plugin.id], mvc,
      methods: plugin.methods.map(({ id, description }) => ({ id, description })),
      components: plugin.components.map(c => ({ ...c, id: plugin.id + '.' + c.id })),
    };
  }

  static async load({ host, query }: PluginRequest) {
    if (query.plugin !== undefined) {
      const plugin = typeof query.plugin === 'string' ? query.plugin : '';
      return { plugins: registry.map(({ id }) => id), selected: await ModelerModel.inspect(host, plugin) };
    }
    if (!localHost(host)) return { error: 'Open the Kant Workbooks from the local Studio checkout.' };
    try {
      const directory = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../reality/src/logos/kant-logic');
      const study = kantStudy(await readKant(directory), query);
      return study ? { study } : { error: 'Unknown Kant Workbook entry or claim.' };
    } catch (error) {
      console.error('Kant Workbook reading failed', error);
      return { error: 'The Kant Workbooks could not be loaded. Check the local Studio checkout.' };
    }
  }
}

export type ModelData = Awaited<ReturnType<typeof ModelerModel.load>>;
