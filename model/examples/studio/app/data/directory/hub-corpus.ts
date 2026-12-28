import { z } from 'zod';
import type { StudioApi } from '../../api.generated';
import { catalogSource } from './bibframe';

const fields = ['titles', 'variants', 'headings', 'citations'] as const;
const request = z.strictObject({
  word: z.string().trim().min(1).max(80).regex(/^[\p{L}\p{N}][\p{L}\p{N}\p{M}]*$/u,
    'Choose one whole word, without spaces or punctuation.'),
  fields: z.array(z.enum(fields)).min(1).max(4).refine(a => new Set(a).size === a.length),
  english: z.boolean(),
  page: z.int().min(0).max(100000),
});
export type CorpusQuery = z.infer<typeof request>;
type Field = typeof fields[number];
type Api = Pick<StudioApi, 'logicframe'>;
type Hub = ReturnType<typeof catalogSource>['result']['catalog'][number];
const pageSize = 6;
const english = 'http://id.loc.gov/vocabulary/languages/eng';

// Space out MARC control characters without moving the UTF-8 spans in the source.
function heading(text: string) {
  return text.replace(/^\d{3}.{2}(?=\$)/, s => ' '.repeat(Buffer.byteLength(s))).replace(/\$[a-z0-9]/g, '  ');
}

async function buildField(api: Api, hubs: Hub[], field: Field) {
  const docs = hubs.flatMap(hub => hub[field].map((text, ordinal) =>
    ({ hub, ordinal, text, english: hub.languages.includes(english) })));
  const documents = docs.map(d => field === 'headings' ? heading(d.text) : d.text);
  const result = await api.logicframe.wordIndex({ documents });
  if (!result.ok) throw new Error('Corpus could not index ' + field + '. Check the Kernel in Monitor.');
  const { terms, positions } = result.output;
  const postings = new Map<string, number[]>();
  const tagged = new Map<string, number[]>();
  for (const [doc, row] of positions.entries()) {
    for (let j = 0; j < row.length; j += 3) {
      const word = terms[row[j]];
      for (const map of docs[doc].english ? [postings, tagged] : [postings]) {
        const list = map.get(word);
        if (list) list.push(doc, row[j + 1], row[j + 2]);
        else map.set(word, [doc, row[j + 1], row[j + 2]]);
      }
    }
  }
  return { field, docs, postings, tagged, taggedCount: docs.filter(d => d.english).length };
}

type Index = Awaited<ReturnType<typeof buildField>>[];
let pending: Promise<Index> | undefined;

// At most 15 field selections × 2 language settings. Page changes and word
// lookups reuse the same small summary, not a separate index for each word.
function distribution(groups: Index, english: boolean) {
  const frequencies = new Map<string, number>();
  let tokens = 0;
  for (const group of groups) {
    for (const [term, positions] of english ? group.tagged : group.postings) {
      const count = positions.length / 3;
      tokens += count;
      frequencies.set(term, (frequencies.get(term) ?? 0) + count);
    }
  }
  const frequent = [...frequencies].filter(([term]) => /^\p{L}[\p{L}\p{M}]{3,}$/u.test(term))
    .sort(([a, n], [b, m]) => m - n || a.localeCompare(b, 'en')).slice(0, 10);
  return { tokens, distinct: frequencies.size, frequent };
}
const summaries = new Map<string, ReturnType<typeof distribution>>();

// The immutable recording is shared by the Studio process. Only the page of
// matching excerpts and a short vocabulary list cross into the browser.
export async function readHubCorpus(api: Api, input: CorpusQuery) {
  const query = request.safeParse(input);
  if (!query.success) throw new Error(query.error.issues[0].message);
  const { word, english, fields: selected, page } = query.data;
  const { result } = catalogSource();
  const index = await (pending ??= Promise.all(fields.map(field => buildField(api, result.catalog, field)))
    .catch(error => { pending = undefined; throw error; }));
  const key = word.toLowerCase();
  const groups = index.filter(g => selected.includes(g.field));
  const scope = [english, ...groups.map(g => g.field)].join('/');
  let summary = summaries.get(scope);
  if (!summary) {
    summary = distribution(groups, english);
    summaries.set(scope, summary);
  }
  const hubs = new Set<string>();
  const rows = [];
  const counts = [];
  let documents = 0, matches = 0;
  for (const group of index) {
    const { field, docs } = group;
    const words = english ? group.tagged : group.postings;
    const hits = words.get(key) ?? [];
    const size = english ? group.taggedCount : docs.length;
    counts.push({ field, size, mentions: hits.length / 3 });
    if (!selected.includes(field)) continue;
    documents += size;
    for (let j = 0; j < hits.length; j += 3) {
      const { hub, text, ordinal } = docs[hits[j]];
      hubs.add(hub.id);
      if (Math.floor(matches++ / pageSize) !== page) continue;
      const start = hits[j + 1], end = hits[j + 2];
      const bytes = Buffer.from(text);
      rows.push({
        field, ordinal, id: hub.id, title: hub.titles[0], start, end,
        before: bytes.toString('utf8', 0, start), match: bytes.toString('utf8', start, end),
        after: bytes.toString('utf8', end),
      });
    }
  }
  return { query: query.data, counts, ...summary, documents, matches, hubs: hubs.size, rows, pageSize };
}
export type CorpusPage = Awaited<ReturnType<typeof readHubCorpus>>;
