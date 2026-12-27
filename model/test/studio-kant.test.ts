import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, it, vi } from 'vitest';
import { readKant } from '../../reality/src/logos/kant-logic/workbooks';
import { kantStudy } from '../examples/studio/app/data/model/kant';
import { ModelerModel } from '../examples/studio/app/model/model';

const directory = join(__dirname, '../../reality/src/logos/kant-logic');
const corpus = await readKant(directory);

it('reads the Kant component Workbooks and Logogenesis without treating the family indexes as studies', () => {
  expect(corpus.index.map(b => b.file).sort()).toEqual(readdirSync(directory)
    .filter(file => file.endsWith('-WORKBOOK.md') && !file.endsWith('-PILOT-WORKBOOK.md')).sort());
  expect(corpus.readings).toHaveLength(133);
  expect(corpus.claimCount).toBe(289);
  expect(corpus.readings.every(e => e.review === 'review_pending')).toBe(true);
  const syllogism = kantStudy(corpus, { claim: 'kant-syllogism-ground-division-c2b' })!;
  expect(syllogism.entry.claims).toHaveLength(6);
  expect(syllogism.focus).toBe('kant-syllogism-ground-division-c2b');
  expect(kantStudy(corpus, { entry: 'kant-subjpath-syllogism' })?.entry.summaries).toHaveLength(2);
});

it('follows each of the four Logogenesis branches through the Studio guide without adding Workbook relations', () => {
  const start = kantStudy(corpus, {})!;
  expect(start.entry.id).toBe('kant-subjpath-fourfold');
  expect(start.branches.map(b => b.name)).toEqual(['Quantity', 'Quality', 'Relation', 'Modality']);
  expect(start.branches.map(b => b.id)).toEqual(start.entry.relations.map(r => r.target));
  for (const branch of start.branches) {
    expect(kantStudy(corpus, { entry: branch.id })?.axis).toEqual(branch);
    for (const step of branch.steps) {
      const reading = kantStudy(corpus, step.claim ? { claim: step.claim, axis: branch.id } : { entry: step.id, axis: branch.id });
      expect(reading?.entry.id).toBe(step.id);
      expect(reading?.axis?.name).toBe(branch.name);
    }
  }
  expect(kantStudy(corpus, { entry: 'kant-subj', axis: start.branches[0].id })?.axis).toBeUndefined();
});

it('distinguishes source from commentary and keeps incomplete citations and unresolved targets visible', () => {
  const schema = kantStudy(corpus, { entry: 'kant-trans-principles-schema' })!;
  const source = readFileSync(join(directory, 'principles.md'), 'utf8').split('\n');
  expect(schema.entry.claims[0].evidence[0]).toMatchObject({
    kind: 'Source', start: 117, end: 139, text: source.slice(116, 139).join('\n'),
  });
  const citations = corpus.readings.flatMap(e => e.claims.flatMap(c => c.evidence));
  expect(citations).toHaveLength(390);
  expect(citations.some(c => c.kind === 'Distillation')).toBe(true);
  expect(citations.filter(c => c.text === null).map(c => c.file + ':' + c.start + '-' + c.end).sort()).toEqual([
    'SYLLOGISM-DISTILLATION.md:167-205', 'idea.md:437-456', 'idea.md:459-461', 'idea.md:459-465', 'idea.md:461-465',
  ]);
  const relations = corpus.readings.flatMap(e => e.relations);
  expect(relations).toHaveLength(163);
  expect(relations.filter(r => !r.title).map(r => r.target)).toEqual(['kant-trans-ideas']);
  expect(relations.filter(r => r.title && r.missing.length).map(r => r.missing)).toEqual([['kant-trans-aesthetic-time-c2']]);
});

it('keeps local Workbook selection separate from the existing Plugin inspector', async () => {
  const host = 'localhost';
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(join(__dirname, '../examples/studio'));
  try {
    expect((await ModelerModel.load({ host, query: {} })).study?.entry.id).toBe('kant-subjpath-fourfold');
    expect((await ModelerModel.load({ host, query: { entry: '../concept.md' } })).error).toMatch(/Unknown/);
    expect((await ModelerModel.load({ host, query: { claim: ['bad'] } })).error).toMatch(/Unknown/);
    expect((await ModelerModel.load({ host: 'example.org', query: {} })).error).toMatch(/local Studio/);
    const inspector = await ModelerModel.load({ host, query: { plugin: 'baseframe' } });
    expect(inspector.selected?.id).toBe('baseframe');
  } finally {
    cwd.mockRestore();
  }
});
