import type { PluginRequest } from '@sdk/sdsl/idea';
import { summarize, type Overview, type OverviewOperation, type OverviewRequest } from './locations';
import type { repository } from '../../model/suppliers';
import { checkPartners } from './experiment';
import type { SmlApi } from '../../server/sml';

export function loadDashboard(query: PluginRequest['query'], overview: OverviewOperation) {
  const by = query.by === 'city' ? 'city' : 'state';
  const group = typeof query.group === 'string' ? query.group.trim() : '';
  const page = Number(query.page);
  return overview({
    by,
    ...(query.experiment === 'locations' ? { experiment: 'locations' } : {}),
    ...(group && group.length <= 500 ? { group } : {}),
    page: Number.isSafeInteger(page) && page > 0 ? page : 1,
  });
}

export async function overview(input: OverviewRequest, sml: SmlApi, store: ReturnType<typeof repository>, directory: string): Promise<Overview> {
  const { addresses, overview } = await store.$transaction(async db => {
    const orderBy = [{ name: 'asc' }, { id: 'asc' }] as const;
    const addresses = await db.supplier.findMany({ select: { id: true, address: true }, orderBy: [...orderBy] });
    const { ids, ...summary } = summarize(addresses, input);
    const rows = await db.supplier.findMany({ where: { id: { in: ids } }, orderBy: [...orderBy] });
    return { addresses, overview: { ...summary, directory, rows } };
  }, { isolationLevel: 'RepeatableRead' });
  if (!input.experiment) return overview;

  // Both arms use the same population. Directory selection only affects the table.
  const state = input.by === 'state' ? overview : summarize(addresses, { by: 'state' });
  const city = input.by === 'city' ? overview : summarize(addresses, { by: 'city' });
  const check = await checkPartners(sml, state, city);
  return { ...overview, comparison: { state: state.pairs, city: city.pairs, check } };
}
