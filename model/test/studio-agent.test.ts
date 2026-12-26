import { fileURLToPath } from 'node:url';
import { expect, it, vi } from 'vitest';
import { readKosa } from '../../reality/src/logos/kosa-logic/workbooks/graph';
import { readProjection } from '../../reality/src/logos/kosa-logic/workbooks/loka-3.27/projection';
import { examine, inquiry, reviewMethod } from '../../reality/src/logos/kosa-logic/workbooks/loka-3.27/inquiry';
import { AgentModel } from '../examples/studio/app/model/agent';
import { workbook } from '../examples/studio/app/data/agent/kosa';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { agentOperations } from '../examples/studio/agent';

const root = fileURLToPath(new URL('../../', import.meta.url));
const corpus = await readKosa(root);
function select(id: string, location?: string) {
  const result = workbook(corpus, id, location);
  if (!result.reading) throw new Error(result.error);
  return result;
}

it('keeps the three selections and every draft claim traceable to the paired studies', () => {
  const { index, counts } = select('1.01');
  expect(['Dhātu', 'Indriya', 'Loka'].map(name => index.filter(r => r.chapter === name).length)).toEqual([48, 73, 44]);
  expect(counts).toEqual({ topics: 221, claims: 504, relations: 412 });
  expect(select('loka-327-recurrence-c2').reading.verse).toBe('3.27');
  expect(workbook(corpus, '3.45')).toHaveProperty('error');
  expect(workbook(corpus, '../../README.md')).toHaveProperty('error');
  const studies = new Map(corpus.readings.map(r => [r.verse, r.base]));
  const topics = corpus.readings.flatMap(r => r.topics);
  const records = topics.flatMap(t => [...t.claims, ...t.relations]);
  const citations = records.flatMap(r => r.metadata.evidence);
  expect(citations).toHaveLength(567);
  for (const { verse, study, start, end, excerpt } of citations) {
    const base = studies.get(verse)!;
    expect((study === 'Kārikā' ? base.kārikā : base.bhāṣya).slice(start - 1, end).join('\n')).toBe(excerpt);
  }
  for (const topic of topics) for (const claim of topic.claims) {
    expect(agentOperations.claim.request.safeParse({ id: claim.id }).success).toBe(true);
    expect(agentOperations.claim.response.parse(claim)?.metadata.review).toBe('review_pending');
  }
});

it('preserves the opening topic transition and its other verse, and the two premises at 1.03', () => {
  const opening = select('dhatu-101-teacher-c2');
  expect(opening.reading.principle).not.toContain('## 1.02');
  const link = opening.links.find(r => r.id === 'dhatu-101-teacher/r1')!;
  expect(link).toMatchObject({ target: 'dhatu-102-attainment', metadata: { targetClaimIds: [] } });
  const other = link.metadata.evidence[1];
  expect(other).toMatchObject({ verse: '1.02', start: 41, end: 47 });
  expect(select(other.verse, 'bhasya.41.47').passage).toEqual({ study: 'bhāṣya', start: 41, end: 47 });
  expect(select(other.verse, 'bhasya.41.9999').passage).toBeNull();
  const grouped = select('dhatu-102-attainment').links.find(r => r.id === 'dhatu-103-need/r1')!;
  expect(grouped.metadata.sourceClaimIds).toEqual(['dhatu-103-need-c1', 'dhatu-103-need-c2']);
  expect(grouped.target).toBe('dhatu-102-attainment-c2');
});

it('retains competing explanations and resolves the moon relation in both directions', () => {
  const topic = select('1.08').reading.topics.find(t => t.id === 'dhatu-108-appropriation')!;
  expect(topic.claims.map(c => c.metadata.modality)).toEqual(['first_explanation', 'second_explanation', 'third_explanation']);
  const moon = select('indriya-253-moon-c2');
  const other = select('indriya-234-association-c1');
  for (const { links } of [moon, other]) {
    expect(links).toContainEqual(expect.objectContaining({ source: moon.focus, target: other.focus }));
  }
});

it('exposes a local, read-only claim through the generated Studio API', async () => {
  const input = { id: 'indriya-253-moon-c2' };
  expect(await studioApi({ host: 'example.org' }).agent.claim(input)).toBeNull();
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(fileURLToPath(new URL('../examples/studio/', import.meta.url)));
  try {
    const claim = await studioApi({ host: 'localhost' }).agent.claim(input);
    expect(claim?.metadata).toMatchObject({
      verse: '2.53', line: 31, modality: 'commentary', evidence: [{ study: 'Bhāṣya', start: 114, end: 125 }],
    });
  } finally {
    cwd.mockRestore();
  }
});

it('opens the guided inquiry with both citations from the selected Loka claims', async () => {
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(fileURLToPath(new URL('../examples/studio/', import.meta.url)));
  try {
    const book = await AgentModel.load({ host: 'localhost', query: { verse: '3.27', study: 'inquiry' } });
    if (!('inquiry' in book) || !book.inquiry) throw new Error('Inquiry missing');
    expect(book.startInquiry).toBe(true);
    const { rule, examples } = book.inquiry.citations;
    expect(rule).toMatchObject({ study: 'Kārikā', start: 96, end: 98 });
    expect(examples).toMatchObject({ study: 'Bhāṣya', start: 76, end: 82 });
    expect(examples.excerpt).toMatch(/Formations\s+from Ignorance/);
    expect(await AgentModel.load({ host: 'example.org', query: { verse: '3.27', study: 'inquiry' } })).toHaveProperty('error');
  } finally {
    cwd.mockRestore();
  }
});

it('keeps kinds, named transitions and the limits of the selection distinct', () => {
  const study = inquiry(readProjection(root));
  expect(study.members).toHaveLength(11);
  expect(new Set(study.candidates).size).toBe(81);
  expect(new Set(study.named).size).toBe(9);
  expect(examine(study, 'ignorance', 'formations')).toMatchObject({ allowed: true, named: true });
  expect(examine(study, 'craving', 'formations')).toMatchObject({ allowed: true, named: false });
  expect(examine(study, 'aging_death', 'ignorance')).toMatchObject({ allowed: true, named: false });
  expect(examine(study, 'birth', 'formations')).toMatchObject({ allowed: false, named: false });
  expect(() => examine(study, 'six_essences', 'formations')).toThrow(/members/);
});

it('lets the reviewed task govern the next Agent turn without granting editorial approval', async () => {
  const study = inquiry(readProjection(root));
  const reason = 'The passage names Ignorance here.';
  const a = await reviewMethod(study, 'attribute', 'craving', 'formations', reason);
  const b = await reviewMethod(study, 'explore', 'craving', 'formations');
  expect(a.first.output).toEqual(b.first.output);
  expect(a.view.status).toBe('hypothesis');
  expect(a.view.justification.rationale).toBe(reason);
  expect(a.view.provenance.agentId).toBe('local-reader');
  expect(b.view.provenance.agentId).toBe('example-editor');
  expect(a.method).toBe('MemberTransition');
  expect(a.second.output).toEqual(study.named);
  expect(b.method).toBe('AllowsTransition');
  expect(b.second.output).toEqual(study.candidates);
  expect(a.second.output).not.toContain(a.test.selected);
  expect(b.second.output).toContain(b.test.selected);
  await expect(reviewMethod({ ...study, judgment: { ...study.judgment, proposedMethod: 'publish' } },
    'attribute', 'craving', 'formations')).rejects.toThrow('Unknown review method');
});
