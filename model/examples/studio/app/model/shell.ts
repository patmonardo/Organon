import { z } from 'zod';
import type { PluginRequest } from '@sdk/sdsl/idea';
import workflows from '@gds/Doctrine/DATASET/shell.json';
import comparisons from '@gds/Doctrine/DATASET/shell-pairs.json';
import { CatalogModel } from './catalog';

const examples = z.array(z.object({
  id: z.enum(['cluster', 'referrals', 'classify', 'documents', 'gql']),
  title: z.string(), input: z.string(), output: z.string(),
  calls: z.array(z.object({
    name: z.string(), mode: z.string(),
    settings: z.record(z.string(), z.json()),
    options: z.record(z.string(), z.string()),
  })).min(1),
})).parse(workflows);

export class ShellModel {
  static async load({ host, query }: PluginRequest) {
    // The Catalog owns the connection and recorded fallback. Shell selects operations only.
    const { entries, source, purposes } = await CatalogModel.load({ host, query: {} });
    const operations = entries.flatMap(row => row.type === 'operation' ? [row] : []);
    const registry = new Map(operations.map(row => [row.name, row]));
    const guides = examples.filter(guide =>
      guide.calls.every(call => registry.get(call.name)?.modes.includes(call.mode)));
    const pairs = comparisons.filter(pair => pair.choices.every(choice => registry.has(choice.name)));
    const components = operations.map(row => ({
      ...row,
      namespace: row.operator.slice(0, row.operator.lastIndexOf('.')),
      purpose: purposes[row.name],
      comparisons: pairs.filter(pair => pair.choices.some(choice => choice.name === row.name)),
    }));
    const initial = query.component ?? query.namespace;
    return { source, components, guides, initial: typeof initial === 'string' ? initial : '' };
  }
}

export type ShellManual = Awaited<ReturnType<typeof ShellModel.load>>;
