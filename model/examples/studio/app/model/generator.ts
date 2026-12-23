import { cookies, headers } from 'next/headers';
import { z } from 'zod';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { inspectorReads } from '../api.generated';
import { application } from '../components';
import { activeMonitor, localHost, sessionCookie } from './monitor';
import { studioApi } from './plugin-api';
import { runtimeContract } from './runtime-contract';

async function inspect(operation: string, text: string, execute: boolean) {
  'use server';
  const host = (await headers()).get('host');
  if (!localHost(host)) throw new Error('Open Studio locally.');
  if (typeof text !== 'string' || text.length > 100_000) throw new Error('Expected a TSJSON example.');
  const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
  const api = studioApi({ host, monitor });
  const payload = z.json().parse(JSON.parse(text));
  const result = await api.generator.validate({ operation, payload });
  if (!result.valid) return { error: result.issues.map(i => (i.path || 'request') + ' · ' + i.message).join('\n') };
  if (!execute) return { value: JSON.stringify(result.value, null, 2) };
  const read = inspectorReads(api).get(operation);
  if (!read) return { error: 'This operation is available for validation only.' };
  try {
    return { value: JSON.stringify(await read(payload), null, 2) };
  } catch (error) {
    return { error: error instanceof Error ? error.message : 'Model read failed.' };
  }
}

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
  return { items, initial, contract, local: localHost(host), source: await api.generator.source({}), inspect };
}
