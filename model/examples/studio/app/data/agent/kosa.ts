import type { Kosa } from '../../../../../../reality/src/logos/kosa-logic/workbooks/graph';

type Reading = Kosa['readings'][number];
type Topic = Reading['topics'][number];
export type Claim = Topic['claims'][number];
export type Evidence = Claim['metadata']['evidence'][number];

export type Passage = { study: keyof Reading['base']; start: number; end: number };

function passage(reading: Reading, location: string): Passage | null {
  const match = /^(karika|bhasya)\.(\d+)\.(\d+)$/.exec(location);
  if (!match) return null;
  const study = match[1] === 'bhasya' ? 'bhāṣya' : 'kārikā';
  const start = Number(match[2]), end = Number(match[3]);
  return start > 0 && end >= start && end <= reading.base[study].length ? { study, start, end } : null;
}

export function workbook({ readings, graph }: Kosa, selection: string, location = '') {
  const reading = readings.find(r => r.verse === selection ||
    r.topics.some(t => t.id === selection || t.claims.some(c => c.id === selection)));
  if (!reading) return { error: 'That entry is outside the Kośa selection.' } as const;
  const focus = reading.topics.find(t => t.id === selection)?.claims[0].id ??
    (selection === reading.verse ? reading.topics[0].claims[0].id : selection);
  const entries = new Set(reading.topics.map(t => t.id));
  const topics = readings.flatMap(r => r.topics);
  const relations = topics.flatMap(t => t.relations);
  const links = relations.filter(r => entries.has(r.metadata.sourceEntryId) || entries.has(r.metadata.targetEntryId));
  const linked = new Set(links.flatMap(({ metadata: m }) =>
    [m.sourceEntryId, m.targetEntryId, ...m.sourceClaimIds, ...m.targetClaimIds]));
  const labels = Object.fromEntries(graph.nodes.filter(n => linked.has(n.id))
    .map(n => [n.id, { label: n.label, verse: n.metadata.verse }]));
  const index = readings.map(r => ({
    verse: r.verse, chapter: r.chapter, title: r.title,
    search: r.topics.flatMap(t => [t.label, ...t.claims.map(c => c.label)]).join(' '),
    claims: r.topics.flatMap(t => t.claims.map(c => c.id)),
  }));
  return {
    reading, focus, index, links, labels, passage: passage(reading, location),
    counts: { topics: topics.length, claims: graph.nodes.length - topics.length, relations: relations.length },
  };
}
export type Workbook = Extract<ReturnType<typeof workbook>, { reading: Reading }>;

// Keep the wording and the two study locations attached to the underlying claims.
export function transitionEvidence(reading: Reading) {
  const claims = reading.topics.flatMap(topic => topic.claims);
  function citation(id: string, source: Evidence['study']) {
    const evidence = claims.find(c => c.id === id)?.metadata.evidence.find(e => e.study === source);
    if (!evidence) throw new Error('Missing inquiry evidence for ' + id);
    return { claim: id, ...evidence };
  }
  return {
    rule: citation('loka-327-recurrence-c1', 'Kārikā'),
    examples: citation('loka-327-examples-c1', 'Bhāṣya'),
  };
}
