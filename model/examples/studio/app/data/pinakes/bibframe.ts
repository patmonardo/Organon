import { execFile } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { gunzipSync } from 'node:zlib';
import { z } from 'zod';

const id = z.string().min(1);
const witness = z.object({
  hub: id, uri: id, title: z.string().nullable(), contribution: id, primary: z.boolean(), links: z.tuple([id, id, id]),
});
const field = z.object({ name: id, dtype: id, nulls: z.int().nonnegative(), distinct: z.int().nonnegative() });
const schema = (...names: string[]) => z.array(field).length(names.length)
  .refine(fields => fields.every((f, i) => f.name === names[i]));
const components = z.object({
  columns: z.array(field), rows: z.int().positive(), link: z.array(id).min(1), path: z.array(id).min(1),
  result: z.string().length(64), replay: z.string().length(64),
}).refine(c => c.result === c.replay);
const hub = z.object({
  id, uri: id, titles: z.array(id).min(1), variants: z.array(z.string()), headings: z.array(id),
  languages: z.array(id), citations: z.array(id), identifiers: z.array(id), relations: z.array(z.tuple([id, id])),
});
const study = z.object({
  catalog: z.array(hub),
  components: z.tuple([components, components]),
  schemas: z.tuple([
    schema('id', 'label', 'value', 'datatype', 'language'),
    schema('id', 'source', 'target', 'kind'),
    schema('id', 'agent', 'contributions'),
  ]),
  class: id,
  hubs: z.int().positive(), nodes: z.int().positive(), links: z.int().positive(), paths: z.int().positive(),
  agents: z.array(z.object({ id, uri: id, hubs: z.int().positive(), paths: z.array(witness).min(1) })).min(1),
}).refine(r => r.paths === r.agents.reduce((sum, a) => sum + a.paths.length, 0)
  && r.hubs === r.catalog.length && new Set(r.catalog.map(h => h.id)).size === r.hubs
  && r.agents.every(a => a.hubs === new Set(a.paths.map(p => p.hub)).size
    && a.paths.length === new Set(a.paths.map(p => JSON.stringify(p.links))).size)
  && r.components.every(c => c.rows === r.agents.length)
  && new Set(r.agents.map(a => a.id)).size === r.agents.length
  && [r.nodes, r.links, r.agents.length].every((n, i) => r.schemas[i][0].distinct === n));

function recording() {
  const source = readFileSync(resolve(process.cwd(), '../../../gds/fixtures/collections/dataset/baseframe/hubs.study.json.gz'));
  const result = study.parse(JSON.parse(gunzipSync(source).toString('utf8')));
  const script = readFileSync(resolve(process.cwd(), '../../../gds/examples/dataset_bf_rdf.rs'), 'utf8');
  const support = readFileSync(resolve(process.cwd(), '../../../gds/examples/support/bibframe.rs'), 'utf8');
  const inspect = support.match(/pub fn inspect[\s\S]+?\n}/)?.[0] ?? support;
  const pairs = result.agents.reduce((sum, a) => sum + a.hubs, 0);
  const changed = result.agents.filter(a => a.hubs < a.paths.length).length;
  return { result, script, inspect, pairs, changed };
}

let saved: ReturnType<typeof recording> | undefined;
// Reading aids stay outside the Kernel recording. These Library of Congress
// authority labels cover the opening page and the two guided searches.
// Source: https://id.loc.gov/authorities/names/{id}.json, mads:authoritativeLabel.
// A Hub can have multiple Agents. Its MARC heading cannot identify each one.
const authorities = new Map([
  ['n2024047518', 'Lê, Phương Quỳnh'],
  ['n78095330', 'United States'],
  ['n79021425', 'Bach, Johann Sebastian, 1685-1750'],
  ['n80022788', 'Mozart, Wolfgang Amadeus, 1756-1791'],
  ['n79041716', 'Catholic Church'],
  ['n79129204', 'Handel, George Frideric, 1685-1759'],
  ['n79107741', 'Beethoven, Ludwig van, 1770-1827'],
  ['n50045716', 'Boisselier, Jean'],
  ['n79079622', 'Buddhadatta'],
  ['no2021072110', 'Bruna Castro, Carolina'],
]);

const englishTitles = new Map([
  ['Six livres de la République. Selections.', 'Six Books of the Commonwealth. Selections.'],
  ['So gehst du nun, mein Jesu, hin; arranged. English', 'So You Depart, My Jesus. English arrangement.'],
  ['Ihr Kinder des Staubes, erzittert und bebet', 'You Children of Dust, Tremble and Quake'],
  ['Tu caro, caro sei il dolce mio tesoro', 'You, My Love, Are My Sweet Treasure'],
  ['Missa solemnis. Benedictus', 'Solemn Mass. Blessed Is He'],
  ['Filosofía política y filosofía del derecho, límites y encuentros en Hegel',
    'Political Philosophy and the Philosophy of Right — Limits and Encounters in Hegel'],
]);

export function catalogSource() {
  const { result } = saved ??= recording();
  return { result, authorities, englishTitles };
}

const pageSize = 7;
export function browseHubs(search: string, page: number) {
  const term = z.string().trim().max(120).parse(search).toLowerCase();
  z.int().nonnegative().parse(page);
  const { result, script, inspect, pairs, changed } = saved ??= recording();
  const { nodes, links, paths, agents, hubs, schemas } = result;
  const start = page * pageSize;
  const rows = [];
  let total = 0;
  for (const a of agents) {
    const authority = a.uri.match(/^http:\/\/id\.loc\.gov\/rwo\/agents\/([a-z0-9]+)$/)?.[1];
    const name = authority && authorities.get(authority);
    const index = term ? a.paths.findIndex(p => p.title?.toLowerCase().includes(term) ||
      (p.title && englishTitles.get(p.title)?.toLowerCase().includes(term)) ||
      p.uri.toLowerCase().includes(term) || p.hub === term || p.contribution === term) : 0;
    if (index < 0 && !name?.toLowerCase().includes(term) && !a.uri.toLowerCase().includes(term) && a.id !== term) continue;
    if (total >= start && rows.length < pageSize) rows.push({
      ...a, name, authority: name ? 'https://id.loc.gov/authorities/names/' + authority : undefined,
      index: Math.max(0, index),
      paths: a.paths.map(p => ({ ...p, english: p.title ? englishTitles.get(p.title) : undefined })),
    });
    total++;
  }
  return { nodes, links, paths, hubs, agents: agents.length, script, schemas, hubClass: result.class,
    components: result.components, inspect, pairs, changed, page, start, total, rows };
}
export type HubsPage = ReturnType<typeof browseHubs>;

// Keep the million-Link graph on the host. The browser cannot specify a program,
// an executable or a file. Concurrent checks share a single native collection.
let pending: Promise<boolean> | undefined;
export function verifyHubs() {
  if (pending) return pending;
  const { result } = saved ??= recording();
  const binary = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/examples/dataset_bf_rdf');
  pending = new Promise<boolean>((accept, reject) => {
    execFile(/* turbopackIgnore: true */ binary, ['--studio'], { timeout: 90000, maxBuffer: 32 * 1024 * 1024, encoding: 'utf8' },
      (error, stdout) => {
        if (error) return reject(new Error(error.code === 'ENOENT'
          ? 'Build the example with cargo build --locked -p gds --example dataset_bf_rdf.'
          : 'The BIBFRAME example failed. Check the Parquet fixtures and rebuild dataset_bf_rdf.'));
        try {
          const live = study.parse(JSON.parse(stdout));
          accept(JSON.stringify(live) === JSON.stringify(result));
        } catch {
          reject(new Error('Unexpected Kernel reply. Rebuild the dataset_bf_rdf example.'));
        }
      });
  }).finally(() => { pending = undefined; });
  return pending;
}
