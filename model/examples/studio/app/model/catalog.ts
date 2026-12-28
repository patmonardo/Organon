import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { applicationScope } from '@sdk/execution/application-rest';
import { cookies } from 'next/headers';
import { activeMonitor, livePort, localHost, sessionCookie } from '../server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import descriptions from '@gds/Doctrine/DATASET/shell-index.json';
import workflows from '@gds/Doctrine/DATASET/shell.json';
import { framePort, frameTransport } from '../server/frame-port';
import { loadDirectory } from '../server/directory';
import { checkout } from '../server/source';
import { methodCatalog } from '../data/directory/methods';
import { registry as installed, requirements } from '../data/directory';
import { directoryLexicon } from '../data/directory/grammar';
import { studioCatalog } from '../data/directory/studio-catalog';

const purposes: Record<string, string> = { ...descriptions };
for (const workflow of workflows) {
  for (const call of workflow.calls) purposes[call.name] = call.purpose;
}
// Only the Studio server selects the Kernel, credentials and catalog scope.
async function formService() {
  const id = (await cookies()).get(sessionCookie)?.value;
  return createAgentApi(activeMonitor(id)?.liveKernel() ?? livePort).form;
}

async function inspect(host: string | null, saved: boolean, resources: boolean) {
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
    if (resources || !localHost(host)) return { source: 'offline' as const, entries: [] };
    try {
      const result = await createAgentApi(framePort(host)).form.catalog(applicationScope());
      if (result.ok) {
        const entries = result.output.entries.filter(row => row.type === 'operation' || row.type === 'component');
        return { source: 'cli' as const, entries };
      }
    } catch { /* No inventory is available when the CLI fails. */ }
    return { source: 'unavailable' as const, entries: [] };
  }
  try {
    const form = await formService();
    const result = await form.catalog(applicationScope());
    if (!result.ok) throw result.error;
    return { ...result.output, source: 'live' as const };
  } catch {
    return { source: 'unavailable' as const, entries: [] };
  }
}

export class CatalogModel {
  static grammar() {
    return { lexicon: directoryLexicon(installed) };
  }

  static async dataset(host: string | null) {
    if (!localHost(host)) return { dataset: null, error: 'Open the Directory Dataset from the local Studio checkout.' };
    try {
      return { dataset: await loadDirectory() };
    } catch (cause) {
      return { dataset: null, error: cause instanceof Error ? cause.message : 'The Directory Dataset is unavailable.' };
    }
  }

  static async directory({ host, query }: PluginRequest) {
    const { hol } = await import('../server/finite-image');
    const study = query.query;
    const { source, entries } = await inspect(host, false, false);
    return {
      directory: {
        query: study === 'coverage' || study === 'registry' || study === 'shared' ||
          study === 'distinct' || study === 'counts' || study === 'methods' ? study : 'entries',
        path: typeof query.entry === 'string' ? query.entry : undefined,
        registry: installed, requirements, catalog: { source, entries: entries.filter(row => row.type === 'operation') },
      },
      hol, transport: frameTransport(),
    } as const;
  }

  static async workspace(request: PluginRequest) {
    const { group, view } = request.query;
    const branch: 'operations' | 'components' | 'resources' | undefined = group === 'components' || group === 'resources' || group === 'operations' ? group
      : view === 'form' || view === 'saved' ? 'operations' : undefined;
    // The installed Directory is independent of Kernel availability.
    const studio = methodCatalog();
    if (!branch) return { studio, kernel: undefined };
    const catalog = await CatalogModel.load(request);
    const entries = catalog.entries.filter(row => {
      if (branch === 'operations') return row.type === 'operation';
      if (branch === 'components') return row.type === 'component';
      return row.type !== 'operation' && row.type !== 'component';
    });
    return { studio, kernel: { ...catalog, branch, entries, saved: view === 'saved' } };
  }

  static async studio(host: string | null) {
    const { repo } = await checkout(host);
    return studioCatalog(repo);
  }

  static async load({ host, query }: PluginRequest) {
    const initialGroup = typeof query.group === 'string' ? query.group : undefined;
    const catalog = await inspect(host, query.view === 'saved', initialGroup === 'resources');
    const initialFrame = initialGroup === 'components' && typeof query.frame === 'string' ? query.frame : '';
    const datasetSource = 'datasetSource' in catalog ? catalog.datasetSource : undefined;
    return { ...catalog, purposes, initialFrame, datasetSource };
  }
}

export type Catalog = Awaited<ReturnType<typeof CatalogModel.load>>;
export type Workspace = Awaited<ReturnType<typeof CatalogModel.workspace>>;
