import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it, vi } from 'vitest';
import { chapterRoot, compileRelation, formRepository, readWorkbook } from '../examples/studio/app/data/directory/logic';
import { logicStudy } from '../examples/studio/app/data/directory/workbooks';
import { readHegel, readStudy, selectStudy } from '../../reality/src/logos/hegel-logic/inference';
import { inspectInference } from '../../logic/src/relative/inference';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { logicOperations } from '../examples/studio/logic';

const root = fileURLToPath(new URL('../../', import.meta.url));
const study = await logicStudy(root);
if (!study.repository) throw new Error(study.error);
const repo = study.repository;
const condition = repo.forms.find(f => f.id === study.selected)!;
const transition = condition.relations.find(r => r.type === 'transitions_to')!;

it('reads chapter Forms from all three spheres with the original source anchors', () => {
  expect(new Set(repo.forms.map(f => f.path.split('/')[0]))).toEqual(new Set(['being', 'essence', 'concept']));
  expect(new Set(repo.forms.map(f => f.path)).size).toBe(36);
  expect(condition.path).toBe('essence/reflection/GROUND-WORKBOOK.md');
  expect(condition.claims[2].evidence).toEqual([{ file: 'ground/condition.txt', start: 275, end: 308 }]);
  expect(study.sources['ground/condition.txt'][526]).toBe('is concrete existence.');
  expect(readWorkbook('other.md', 'Authority: original source text only')).toEqual([]);
  expect(() => formRepository([condition, condition])).toThrow(/distinct/);
});

it('locates every chapter claim in the current source files, including the split Essence text', () => {
  const sources = new Map<string, string[]>();
  for (const form of repo.forms) for (const claim of form.claims) {
    for (const { file, start, end } of claim.evidence) {
      const path = resolve(root, chapterRoot, dirname(form.path), file);
      if (!sources.has(path)) sources.set(path, readFileSync(path, 'utf8').split('\n'));
      const lines = sources.get(path)!;
      const location = `${claim.id} · ${file}:${start}-${end}`;
      expect(start >= 1 && end >= start && end <= lines.length, location).toBe(true);
      expect(lines.slice(start - 1, end).join('\n').trim(), location).not.toBe('');
    }
  }
});

it('resolves the Ground link, retaining the difference between binding and warrant', () => {
  const result = compileRelation(repo, condition, transition);
  expect(result.chart.readings).toHaveLength(1);
  expect(result.candidate).toEqual({
    from: ['hegel-ground-condition-c3'], relation: 'transitions_to',
    to: ['hegel-ground-existence-threshold-c1'], compiler: repo.compiler.id,
    source: 'hegel-ground-condition/r3', review: 'review_pending', warrant: 'unestablished',
  });
  const changed = compileRelation(repo, condition, transition, ['hegel-ground-existence-threshold-c2']);
  expect(changed.chart.conflicts).toHaveLength(1);
  expect(changed.candidate).toBeNull();
  expect(compileRelation(repo, condition, transition).candidate).toEqual(result.candidate);
});

it('requires the named Workbook, both owners and every cited claim', () => {
  const plural = condition.relations.find(r => r.type === 'explicates')!;
  expect(compileRelation(repo, condition, plural).candidate?.from).toHaveLength(3);
  for (const patch of [{ workbook: 'OTHER.md' }, { from: ['missing'] }, { to: ['missing'] },
    { to: transition.from }, { target: condition.id }]) {
    expect(compileRelation(repo, condition, { ...transition, ...patch })).toMatchObject({ status: 'Rejected', candidate: null });
  }
  expect(compileRelation(repo, condition, { ...transition, to: null }, transition.to))
    .toMatchObject({ status: 'Pending', candidate: null });
});

it('keeps every emitted link traceable across the chapter Workbooks', () => {
  for (const form of repo.forms) for (const relation of form.relations) {
    const { candidate, status, destination } = compileRelation(repo, form, relation);
    if (relation.to === null) expect(status).toBe('Pending');
    if (candidate) {
      expect(candidate.from).toEqual(relation.from);
      expect(candidate.to).toEqual(relation.to);
      expect(candidate.review).toBe(form.review);
      expect(candidate.warrant).toBe('unestablished');
      expect(destination?.claims.map(c => c.id)).toEqual(expect.arrayContaining(candidate.to));
    } else expect(status).not.toBe('Resolved');
  }
});

const hegel = await readHegel(resolve(root, chapterRoot));
const induction = 'concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md';

it('locates the two passages and related readings in every Hegel Workbook', () => {
  expect(hegel.studies).toHaveLength(168);
  expect(new Set(hegel.studies.map(s => s.question)).size).toBe(hegel.studies.length);
  for (const [path, text] of hegel.books) {
    for (const [, file] of text.matchAll(/^- (?:Contract reference|sourceFile): `([^`]+)`/gm)) {
      expect(existsSync(resolve(root, chapterRoot, dirname(path), file)), path + ' → ' + file).toBe(true);
    }
  }
  expect(hegel.studies.filter(s => s.entries.length)).toHaveLength(81);
  expect(hegel.entries).toHaveLength(415);
  expect(hegel.relations).toHaveLength(614);
  const claims = hegel.entries.flatMap(e => e.claims);
  expect(claims).toHaveLength(971);
  expect(claims.flatMap(c => c.evidence)).toHaveLength(1356);
  for (const book of hegel.studies) {
    expect(book.passages.map(p => p.label)).toEqual(['Ground', 'Development']);
    expect(book.related.length).toBeGreaterThan(0);
    expect(book.entries.length > 0).toBe(book.path.includes('-PART-'));
  }
  const ids = new Set([...hegel.books.values()].flatMap(text =>
    Array.from(text.matchAll(/^- c\d+\. id: (\S+)/gm), m => m[1])));
  for (const link of hegel.relations) {
    expect(link.from.length).toBeGreaterThan(0);
    for (const id of [...link.from, ...link.to]) expect(ids.has(id), link.id + ' → ' + id).toBe(true);
  }
  expect(hegel.relations.filter(r => !r.to.length)).toHaveLength(68);
});

it('connects the opening deduction of the Concept to its related Workbooks in both directions', () => {
  const introduction = selectStudy(hegel, 'concept/OF-THE-CONCEPT-IN-GENERAL-WORKBOOK.md')!;
  expect(introduction.book.passages).toEqual([
    { label: 'Ground', file: 'concept/concept.txt', start: 8, end: 40 },
    { label: 'Development', file: 'concept/concept.txt', start: 42, end: 400 },
  ]);
  for (const path of ['essence/actuality/SUBSTANCE-WORKBOOK.md', 'concept/DIVISION-IDEA-WORKBOOK.md',
    'concept/subject/CONCEPT-WORKBOOK.md', 'concept/subject/JUDGMENT-WORKBOOK.md']) {
    expect(introduction.book.related.map(r => r.path)).toContain(path);
    expect(selectStudy(hegel, path)!.book.related.map(r => r.path)).toContain(introduction.book.path);
  }
});

it('quotes every passage of the opening deduction once in source order', () => {
  const { markdown, sources } = selectStudy(hegel, 'concept/OF-THE-CONCEPT-IN-GENERAL-WORKBOOK.md')!;
  const source = sources['concept/concept.txt'];
  // A close reading starts with a line-linked heading followed by the source text.
  const passage = /^#+ .+\(concept\.txt#L(\d+)(?:-L(\d+))?\)\n\n((?:>.*\n)+)/gm;
  const covered: number[] = [];
  for (const [, first, last, quote] of markdown.matchAll(passage)) {
    const start = Number(first);
    const end = Number(last ?? first);
    const lines = quote.trimEnd().split('\n').map(line => line.replace(/^> ?/, '').replace(/\\$/, ''));
    expect(lines, 'concept.txt ' + start + '–' + end).toEqual(source.slice(start - 1, end));
    for (let i = start; i <= end; i++) if (source[i - 1].trim()) covered.push(i);
  }
  const expected = source.slice(7, 400).flatMap((line, i) => line.trim() ? [i + 8] : []);
  expect(covered).toEqual(expected);
});

it('rejects out-of-corpus selections, dangling study links and impossible evidence ranges', () => {
  expect(selectStudy(hegel, '../../README.md')).toBeNull();
  const books = new Map(hegel.books);
  const text = books.get(induction)!;
  books.set(induction, text.replace('../SYLLOGISM-WORKBOOK.md', '../ABSENT-WORKBOOK.md'));
  expect(() => readStudy(induction, books, hegel.sources)).toThrow(/Broken study link/);
  books.set(induction, text.replace('[277-285]', '[277-999999]'));
  expect(() => readStudy(induction, books, hegel.sources)).toThrow(/Invalid passage/);
});

it('keeps the link to analogy when the presupposition of induction is withdrawn', () => {
  const view = selectStudy(hegel, induction)!;
  const entry = view.book.entries.find(e => e.id === 'syllo-ref-b-003')!;
  const lines = view.sources[entry.range.file];
  const run = (without?: string) => inspectInference(entry, view.relations, lines, without);
  expect(run().uncited).toEqual([]);
  const result = run('syllo-ref-b-003-c3');
  expect(result.affected).toEqual(['syllo-ref-b-003/r3', 'syllo-ref-b-003/r4']);
  expect(result.uncited).toEqual([{ file: entry.range.file, start: 277, end: 298 }]);
  expect(entry.relations.find(r => r.type === 'transitions_to')?.target).toBe('syllo-ref-c-001');
  expect(run().warrant).toBe('unestablished');
  expect(run().uncited).toEqual([]);
  expect(() => run('syllo-ref-b-002-c1')).toThrow(/Unknown claim/);
  for (const name of ['Measure', 'Law']) {
    const link = view.book.related.find(r => r.label === name)!;
    expect(selectStudy(hegel, link.path)?.book.related.some(r => r.path === induction)).toBe(true);
  }
});

it('exposes logic.inference as a local Studio operation with the same withdrawal result', async () => {
  const input = { entry: 'syllo-ref-b-003', without: 'syllo-ref-b-003-c3' };
  expect(logicOperations.inference.request.safeParse({ entry: '../' }).success).toBe(false);
  expect(await studioApi({ host: 'example.org' }).logic.inference(input)).toBeNull();
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(resolve(root, 'model/examples/studio'));
  try {
    const logic = studioApi({ host: 'localhost' }).logic;
    expect(await logic.inference(input)).toMatchObject({
      entry: input.entry, affected: ['syllo-ref-b-003/r3', 'syllo-ref-b-003/r4'],
      uncited: [{ start: 277, end: 298 }], warrant: 'unestablished',
    });
    expect(await logic.inference({ ...input, without: 'syllo-ref-b-002-c1' })).toBeNull();
  } finally {
    cwd.mockRestore();
  }
});
