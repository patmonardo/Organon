import type { PluginRequest } from '@sdk/sdsl/idea';
import { ChartShapeSchema } from '@/runtime/schema';
import { form, repository } from '@/model/suppliers';

// The CRUD model stores a free-text address. Only group recognizable City, ST endings.
export function summarize(addresses: string[], by: 'city' | 'state') {
  const cities = new Map<string, string>();
  const states = new Set<string>();
  const counts = new Map<string, number>();
  let located = 0;
  for (const address of addresses) {
    const match = /(?:^|\n|,)\s*([^,\n]+?),\s*([a-z]{2})(?:\s+\d{5}(?:-\d{4})?)?\s*$/i.exec(address);
    if (!match) continue;
    const state = match[2].toUpperCase();
    const city = match[1].trim();
    if (!city) continue;
    const key = city.toLowerCase() + ', ' + state;
    const cityLabel = cities.get(key) ?? city + ', ' + state;
    cities.set(key, cityLabel);
    states.add(state);
    const label = by === 'city' ? cityLabel : state;
    counts.set(label, (counts.get(label) ?? 0) + 1);
    located++;
  }
  const series = Array.from(counts, ([label, value]) => ({ label, value }))
    .sort((a, b) => b.value - a.value || a.label.localeCompare(b.label, 'en'));
  return {
    total: addresses.length, located, states: states.size, cities: cities.size, by,
    chart: series.length ? ChartShapeSchema.parse({
      type: 'chart', title: 'Suppliers by ' + by, series,
    }) : null,
  };
}

export async function load({ query }: PluginRequest) {
  const db = repository();
  const [addresses, rows] = await db.$transaction([
    db.supplier.findMany({ select: { address: true } }),
    db.supplier.findMany({ orderBy: [{ name: 'asc' }, { id: 'asc' }], take: 6 }),
  ], { isolationLevel: 'RepeatableRead' });
  const summary = summarize(addresses.map(row => row.address ?? ''), query.by === 'city' ? 'city' : 'state');
  return { ...summary, directory: form.route, rows };
}

export type Overview = Awaited<ReturnType<typeof load>>;
