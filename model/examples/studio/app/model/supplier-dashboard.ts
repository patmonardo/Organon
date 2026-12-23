import type { StudioApi } from '../api.generated';
import { form, repository } from './suppliers';
import { checkPartners } from './supplier-experiment';
import type { SmlApi } from './sml';

type OverviewOperation = StudioApi['supplierDashboard']['overview'];
type Request = Parameters<OverviewOperation>[0];
export type Overview = Awaited<ReturnType<OverviewOperation>>;
type Address = Pick<Overview['rows'][number], 'id' | 'address'>;

function location(address: string | null) {
  const match = address?.match(/(?:^|\n|,)\s*([^,\n]+?),\s*([a-z]{2})(?:\s+\d{5}(?:-\d{4})?)?\s*$/i);
  if (!match || !match[1].trim()) return null;
  const state = match[2].toUpperCase();
  return { state, city: match[1].trim() + ', ' + state };
}

// Each unordered pair of distinct records has equal weight.
function pairs(n: number) {
  return n < 2 ? 0 : n * (n - 1) / 2;
}

function comparePairs(series: { value: number; pairs: number }[]) {
  const total = pairs(series.reduce((sum, point) => sum + point.value, 0));
  const same = series.reduce((sum, point) => sum + point.pairs, 0);
  return { same, total, probability: total ? same / total : null };
}

export function summarize(rows: Address[], { by, group, page = 1 }: Request) {
  const cities = new Map<string, string>();
  const states = new Set<string>();
  const counts = new Map<string, number>();
  const matches: string[] = [];
  let located = 0;
  for (const row of rows) {
    const place = location(row.address);
    let label = 'unmatched';
    if (place) {
      const key = place.city.toLowerCase();
      const city = cities.get(key) ?? place.city;
      cities.set(key, city);
      states.add(place.state);
      label = by === 'city' ? city : place.state;
      counts.set(label, (counts.get(label) ?? 0) + 1);
      located++;
    }
    if (!group || label === group) matches.push(row.id);
  }
  const series = Array.from(counts, ([label, value]) => ({ label, value, pairs: pairs(value) }))
    .sort((a, b) => b.value - a.value || a.label.localeCompare(b.label, 'en'));
  const pageSize = 6;
  const totalPages = Math.ceil(matches.length / pageSize);
  const current = Math.min(page, totalPages || 1);
  const offset = (current - 1) * pageSize;
  return {
    total: rows.length, located, states: states.size, cities: cities.size, by,
    chart: series.length ? { type: 'chart' as const, title: 'Suppliers by ' + by, series } : null,
    pairs: comparePairs(series),
    withoutGroup: group && counts.has(group) ? comparePairs(series.filter(point => point.label !== group)) : null,
    group: group ?? null, matches: matches.length, page: current, totalPages,
    ids: matches.slice(offset, offset + pageSize),
  };
}

export async function load(input: Request, sml: SmlApi): Promise<Overview> {
  const { addresses, overview } = await repository().$transaction(async db => {
    const orderBy = [{ name: 'asc' }, { id: 'asc' }] as const;
    const addresses = await db.supplier.findMany({ select: { id: true, address: true }, orderBy: [...orderBy] });
    const { ids, ...summary } = summarize(addresses, input);
    const rows = await db.supplier.findMany({ where: { id: { in: ids } }, orderBy: [...orderBy] });
    return { addresses, overview: { ...summary, directory: form.route, rows } };
  }, { isolationLevel: 'RepeatableRead' });
  if (!input.experiment) return overview;

  // Both arms use the same population. Directory selection only affects the table.
  const state = input.by === 'state' ? overview : summarize(addresses, { by: 'state' });
  const city = input.by === 'city' ? overview : summarize(addresses, { by: 'city' });
  const check = await checkPartners(sml, state, city);
  return { ...overview, comparison: { state: state.pairs, city: city.pairs, check } };
}
