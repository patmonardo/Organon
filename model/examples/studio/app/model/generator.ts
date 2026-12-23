import type { PluginRequest } from '@sdk/sdsl/idea';
import { inspectorReads } from '../api.generated';
import { application } from '../components';
import { localHost } from './monitor';
import { studioApi } from './plugin-api';
import { runtimeContract } from './runtime-contract';

export async function load({ host, query }: PluginRequest) {
  const api = studioApi();
  const methods = await api.generator.list({});
  const available = inspectorReads(api);
  const items = await Promise.all(methods.map(async entry => ({
    ...entry,
    title: application.components.find(c => c.id === entry.plugin)!.name,
    readable: available.has(entry.id),
    schemas: await api.generator.describe({ operation: entry.id }),
  })));
  const contract = runtimeContract(query.model);
  const initial = items.find(entry => entry.id === query.operation)?.id ?? contract?.methods[0] ?? 'shell.operations';
  return { items, initial, contract, local: localHost(host), source: await api.generator.source({}) };
}
