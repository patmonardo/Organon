import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { applicationScope } from '@sdk/execution/application-rest';
import { cookies } from 'next/headers';
import { activeMonitor, livePort, localHost, sessionCookie } from '../server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { ShellComponentSchema } from '@sdk/sdsl/shell-component';
import registry from '@gds/fixtures/collections/shell/shell_components.json';
import descriptions from '@gds/Doctrine/DATASET/shell-index.json';
import workflows from '@gds/Doctrine/DATASET/shell.json';
import { framePort, frameTransport } from '../server/frame-port';
import { loadPinakes } from '../server/pinakes';
import { checkout } from '../server/source';
import { methodCatalog } from '../data/pinakes/methods';
import { registry as installed, requirements } from '../data/pinakes';
import { pinakesLexicon } from '../data/pinakes/grammar';
import { studioCatalog } from '../data/pinakes/studio-catalog';
import { formCatalogSchema } from '@/schema/catalog';

// The recorded Shell supplies operation names and modes, never live Config or resources.
const purposes: Record<string, string> = { ...descriptions };
for (const workflow of workflows) {
  for (const call of workflow.calls) purposes[call.name] = call.purpose;
}
const recorded = formCatalogSchema.parse({
  version: 1,
  entries: registry.map(row => ({ ...ShellComponentSchema.parse(row), type: 'operation', defaults: null })),
}).entries;

export const recordedShell = { source: 'offline' as const, entries: recorded };

// Only the Studio server selects the Kernel, credentials and catalog scope.
async function formService() {
  const id = (await cookies()).get(sessionCookie)?.value;
  return createAgentApi(activeMonitor(id)?.liveKernel() ?? livePort).form;
}

async function inspect(host: string | null, saved: boolean, components: boolean) {
  const token = localHost(host) && process.env.ORGANON_APP_TOKEN;
  if (saved) {
    if (token) {
      try {
        const form = await formService();
        const result = await form.savedCatalog(applicationScope());
        if (!result.ok) throw result.error;
        const record = result.output;
        if (!record) return { source: 'empty' as const, entries: [] };
        const { catalog, ...scope } = record;
        return { ...catalog, ...scope, source: 'saved' as const };
      } catch { /* A failed read is distinct from an empty scope. */ }
    }
    return { source: 'unreadable' as const, entries: [] };
  }
  if (!token) {
    // A one-shot CLI can report driver declarations. Session resources and
    // saved catalogs still require the Application Server.
    if (!components || !localHost(host)) return recordedShell;
    try {
      const result = await createAgentApi(framePort(host)).form.catalog(applicationScope());
      if (result.ok) {
        const entries = result.output.entries.filter(row => row.type === 'component');
        if (entries.length) return { source: 'live' as const, componentsOnly: true, entries };
      }
    } catch { /* Keep the recorded Shell available without the executable. */ }
    return { source: 'unavailable' as const, entries: recorded };
  }
  try {
    const form = await formService();
    const result = await form.catalog(applicationScope());
    if (!result.ok) throw result.error;
    return { ...result.output, source: 'live' as const };
  } catch {
    return { source: 'unavailable' as const, entries: recorded };
  }
}

export class CatalogModel {
  static grammar() {
    return { lexicon: pinakesLexicon(installed) };
  }

  static async dataset(host: string | null) {
    if (!localHost(host)) return { dataset: null, error: 'Open the Directory Dataset from the local Studio checkout.' };
    try {
      return { dataset: await loadPinakes() };
    } catch (cause) {
      return { dataset: null, error: cause instanceof Error ? cause.message : 'The Directory Dataset is unavailable.' };
    }
  }

  static async directory({ query }: PluginRequest) {
    const { hol } = await import('../server/finite-image');
    const study = query.query;
    return {
      directory: {
        query: study === 'coverage' || study === 'registry' || study === 'shared' ||
          study === 'distinct' || study === 'counts' || study === 'methods' ? study : 'entries',
        path: typeof query.entry === 'string' ? query.entry : undefined,
        registry: installed, requirements, catalog: recordedShell,
      },
      hol, transport: frameTransport(),
    } as const;
  }

  static methods() {
    return methodCatalog();
  }

  static async studio(host: string | null) {
    const { repo } = await checkout(host);
    return studioCatalog(repo);
  }

  static async load({ host, query }: PluginRequest) {
    const initialGroup = typeof query.group === 'string' ? query.group : undefined;
    const catalog = await inspect(host, query.view === 'saved', initialGroup === 'components');
    const initialFrame = initialGroup === 'components' && typeof query.frame === 'string' ? query.frame : '';
    const datasetSource = 'datasetSource' in catalog ? catalog.datasetSource : undefined;
    return { ...catalog, purposes, initialGroup, initialFrame, datasetSource };
  }
}

export type Catalog = Awaited<ReturnType<typeof CatalogModel.load>>;
