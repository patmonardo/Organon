import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { chapterRoot, compileRelation, formRepository, readWorkbook } from '../examples/studio/app/data/pinakes/logic';
import { logicStudy } from '../examples/studio/app/data/pinakes/workbooks';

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
