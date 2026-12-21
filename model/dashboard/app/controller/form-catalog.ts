import { FormCatalogModel } from '@model/form-catalog';
import { connectApplicationServer } from '@model/application-rest';
import { isWorkbenchHost } from '@model/graph-workbench';
import { shellManual } from '@model/shell-manual';
import { formCatalogSchema } from '@data/schema/form-catalog';

const purposes = Object.fromEntries(shellManual.components.map(c => [c.name, c.purpose]));
const recorded = formCatalogSchema.parse({
  version: 1,
  entries: shellManual.components.map(component => ({ ...component, type: 'operation', defaults: null })),
}).entries;

export async function formCatalog(host: string | null, saved = false) {
  if (saved) {
    if (isWorkbenchHost(host) && process.env.ORGANON_APP_TOKEN) {
      try {
        const model = new FormCatalogModel(connectApplicationServer(AbortSignal.timeout(5000)));
        const record = await model.saved();
        if (!record) return { source: 'empty' as const, purposes, entries: [] };
        const { catalog, ...scope } = record;
        return { ...catalog, ...scope, source: 'saved' as const, purposes };
      } catch { /* A failed read is distinct from an empty scope. */ }
    }
    return { source: 'unreadable' as const, purposes, entries: [] };
  }
  if (!isWorkbenchHost(host) || !process.env.ORGANON_APP_TOKEN) {
    return { entries: recorded, source: 'offline' as const, purposes };
  }
  try {
    const model = new FormCatalogModel(connectApplicationServer(AbortSignal.timeout(5000)));
    const { entries, datasetSource } = await model.inspect();
    return { entries, datasetSource, source: 'live' as const, purposes };
  } catch {
    return { entries: recorded, source: 'unavailable' as const, purposes };
  }
}
