import { GdsTsjsonResponseSchema } from '@organon/logic/dist/schema/tsjson.js';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { ShellComponentSchema } from '@sdk/sdsl/shell-component';
import registry from '@gds/fixtures/collections/shell/shell_components.json';
import descriptions from '@gds/Doctrine/DATASET/shell-index.json';
import workflows from '@gds/Doctrine/DATASET/shell.json';
import { formCatalogSchema, savedCatalogSchema } from '@/schema/form-catalog';

// The recorded Shell supplies operation names and modes, never live Config or resources.
const purposes: Record<string, string> = { ...descriptions };
for (const workflow of workflows) {
  for (const call of workflow.calls) purposes[call.name] = call.purpose;
}
const recorded = formCatalogSchema.parse({
  version: 1,
  entries: registry.map(row => ({ ...ShellComponentSchema.parse(row), type: 'operation', defaults: null })),
}).entries;

// Only the Studio server selects the Kernel, credentials and catalog scope.
async function read(op: 'catalog' | 'savedCatalog', token: string) {
  const port = Number(process.env.ORGANON_APP_PORT ?? 8080);
  if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('Invalid Application Server port');
  const response = await fetch(`http://127.0.0.1:${port}/v0.3/form_eval/${op}`, {
    method: 'POST', cache: 'no-store', redirect: 'error', signal: AbortSignal.timeout(5000),
    headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' },
    body: JSON.stringify({
      user: { username: process.env.ORGANON_WORKBENCH_USER || 'contact-demo' },
      databaseId: process.env.ORGANON_WORKBENCH_DATABASE || 'contact-demo',
    }),
  });
  if (!response.ok) throw new Error('Catalog request failed');
  const result = GdsTsjsonResponseSchema.parse(await response.json());
  if (!result.ok || result.op !== op) throw new Error('Unexpected catalog response');
  return result.data;
}

async function inspect(host: string | null, saved: boolean) {
  const token = host && /^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host) && process.env.ORGANON_APP_TOKEN;
  if (saved) {
    if (token) {
      try {
        const { record } = savedCatalogSchema.parse(await read('savedCatalog', token));
        if (!record) return { source: 'empty' as const, entries: [] };
        const { catalog, ...scope } = record;
        return { ...catalog, ...scope, source: 'saved' as const };
      } catch { /* A failed read is distinct from an empty scope. */ }
    }
    return { source: 'unreadable' as const, entries: [] };
  }
  if (!token) return { source: 'offline' as const, entries: recorded };
  try {
    const catalog = formCatalogSchema.parse(await read('catalog', token));
    return { ...catalog, source: 'live' as const };
  } catch {
    return { source: 'unavailable' as const, entries: recorded };
  }
}

export async function load({ host, query }: PluginRequest) {
  const catalog = await inspect(host, query.view === 'saved');
  const initialGroup = typeof query.group === 'string' ? query.group : undefined;
  const datasetSource = 'datasetSource' in catalog ? catalog.datasetSource : undefined;
  return { ...catalog, purposes, initialGroup, datasetSource };
}

export type Catalog = Awaited<ReturnType<typeof load>>;
