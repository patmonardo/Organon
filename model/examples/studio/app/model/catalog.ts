import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { applicationScope } from '@sdk/execution/application-rest';
import { resolve } from 'node:path';
import type { LogicStudy } from '../data/pinakes/logic';
import { logicStudy } from '../data/pinakes/workbooks';
import { cookies } from 'next/headers';
import { activeMonitor, livePort, localHost, sessionCookie } from '../server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { ShellComponentSchema } from '@sdk/sdsl/shell-component';
import registry from '@gds/fixtures/collections/shell/shell_components.json';
import descriptions from '@gds/Doctrine/DATASET/shell-index.json';
import workflows from '@gds/Doctrine/DATASET/shell.json';
import { checkout } from '../server/source';
import { methodCatalog } from '../data/pinakes/methods';
import { registry as installed } from '../data/pinakes';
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

async function inspect(host: string | null, saved: boolean) {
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
  if (!token) return recordedShell;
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
  static async logic({ host, query }: PluginRequest): Promise<LogicStudy> {
    if (!localHost(host)) return { repository: null, error: 'Open this study from the local Studio checkout.' };
    try {
      return await logicStudy(resolve(/* turbopackIgnore: true */ process.cwd(), '../../..'),
        typeof query.form === 'string' ? query.form : undefined,
        typeof query.relation === 'string' ? query.relation : undefined);
    } catch (error) {
      return { repository: null, error: error instanceof SyntaxError ? error.message : 'The Hegel Workbooks are unavailable in this checkout.' };
    }
  }

  static grammar() {
    return { lexicon: pinakesLexicon(installed) };
  }

  static methods() {
    return methodCatalog();
  }

  static async studio(host: string | null) {
    const { repo } = await checkout(host);
    return studioCatalog(repo);
  }

  static async load({ host, query }: PluginRequest) {
    const catalog = await inspect(host, query.view === 'saved');
    const initialGroup = typeof query.group === 'string' ? query.group : undefined;
    const datasetSource = 'datasetSource' in catalog ? catalog.datasetSource : undefined;
    return { ...catalog, purposes, initialGroup, datasetSource };
  }
}

export type Catalog = Awaited<ReturnType<typeof CatalogModel.load>>;
