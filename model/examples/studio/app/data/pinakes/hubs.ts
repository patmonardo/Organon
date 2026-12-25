import { z } from 'zod';
import { catalogSource } from './bibframe';

// Stable LOC identifiers for a short, intentionally varied first shelf.
const selections = [
  '004b889a-a574-534f-497f-e9fc53c728b1', // Variant title and citation
  '005179b2-1d71-0aa7-84f0-3862f6b72d92', // Both ends of a translation
  '00b90eee-9d25-f354-068e-b2c52f4e3a0d', // Studio translation
  '0005b598-39c1-635a-1e09-b325234cf77c', // Mathematical physics
  '001d923b-c4ee-383c-76ee-1f8636405ba7', // Arrangement
  '0003d064-9147-e810-3010-6ccffcae9458', // Two contributors
];
const request = z.object({
  term: z.string().trim().max(160).default(''), offset: z.int().nonnegative().default(0),
  shelf: z.enum(['selected', 'all', 'english', 'connected']).default('selected'),
  agent: z.string().max(80).optional(), hub: z.string().max(100).optional(),
});
export type HubQuery = z.input<typeof request>;
const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const key = (uri: string) => uri.split('/').at(-1)!;
const english = 'http://id.loc.gov/vocabulary/languages/eng';
const size = 6;

function indexCatalog() {
  const { result, authorities, englishTitles } = catalogSource();
  type Credit = { id: string; uri: string; primary: boolean; contribution: string; links: string[]; hubs: number };
  const credits = new Map<string, Credit[]>();
  for (const a of result.agents) {
    for (const path of a.paths) {
      const rows = credits.get(path.hub) ?? [];
      rows.push({ id: a.id, uri: a.uri, primary: path.primary, contribution: path.contribution, links: path.links, hubs: a.hubs });
      credits.set(path.hub, rows);
    }
  }
  const entries = result.catalog.map(h => {
    const source = h.titles[0];
    const translation = englishTitles.get(source);
    const title = translation || (source === 'Sagesse du Bouddha. English' && h.variants.includes('Wisdom of the Buddha')
      ? 'Wisdom of the Buddha' : source);
    // Only attach a name from a MARC name-title heading to a single primary
    // credit. Other contributors retain their own authority ID.
    const heading = h.headings.map(s => /^1(?:00|10|11)..\$a([^$]+)/.exec(s)?.[1])
      .find(Boolean)?.trim().replace(/[,.]$/, '');
    const rows = credits.get(h.id) ?? [];
    const single = rows.filter(row => row.primary).length === 1;
    const agents = rows.map(row => {
      const name = authorities.get(key(row.uri)) ?? (row.primary && single ? heading : undefined);
      return { ...row, name };
    }).sort((a, b) => Number(b.primary) - Number(a.primary));
    const text = fold([h.id, h.uri, title, ...h.titles, ...h.variants, ...h.identifiers, ...h.headings,
      ...agents.flatMap(a => [a.id, a.uri, a.name, a.contribution])].join('\n'));
    return { h, title, translation, agents, text };
  });
  const byUri = new Map(entries.map(e => [e.h.uri, e]));
  const byId = new Map(entries.map(e => [e.h.id, e]));
  const incoming = new Map<string, { kind: string; uri: string }[]>();
  for (const { h } of entries) {
    for (const [kind, uri] of h.relations) {
      if (!byUri.has(uri)) continue;
      const rows = incoming.get(uri) ?? [];
      rows.push({ kind, uri: h.uri });
      incoming.set(uri, rows);
    }
  }
  const selected = selections.flatMap(s => byUri.get('http://id.loc.gov/resources/hubs/' + s) ?? []);
  function describe({ h, agents, title, translation }: typeof entries[number]) {
    function relation(kind: string, uri: string, reverse: boolean) {
      const linked = byUri.get(uri);
      return { kind: key(kind), uri, reverse, id: linked?.h.id, title: linked?.title };
    }
    return {
      ...h, agents, title, translation, variants: h.variants.filter(Boolean),
      relations: [
        ...h.relations.map(([kind, uri]) => relation(kind, uri, false)),
        ...(incoming.get(h.uri) ?? []).map(r => relation(r.kind, r.uri, true)),
      ],
    };
  }
  return { entries, byId, selected, describe, byUri, incoming };
}

let index: ReturnType<typeof indexCatalog> | undefined;
export function browseCatalog(query: HubQuery) {
  const { shelf, term, agent, hub, offset } = request.parse(query);
  const { entries, selected, describe, byId, byUri, incoming } = index ??= indexCatalog();
  const search = fold(term);
  const source = shelf === 'selected' && !term && !agent && !hub ? selected : entries;
  const matches = hub ? [byId.get(hub)].filter(e => !!e) : source.filter(e =>
    (!search || e.text.includes(search)) &&
    (!agent || e.agents.some(a => a.id === agent)) &&
    (shelf !== 'english' || e.h.languages.includes(english)) &&
    (shelf !== 'connected' || incoming.has(e.h.uri) || e.h.relations.some(([, uri]) => byUri.has(uri))));
  return { total: matches.length, offset, records: matches.slice(offset, offset + size).map(describe) };
}
export type CatalogPage = ReturnType<typeof browseCatalog>;
