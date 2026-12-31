import { describe, expect, it } from 'vitest';
import { RootAgent } from '../src/agent/RootAgent';
import { reflectDivision, type Division } from '../src/reflection/division';
import { reviewDivision, type CaseStudy } from '../src/reflection/review-division';

const division: Division = { genus: 'G', members: ['A', 'B'], respect: 'one attribute' };
const sample = [
  { id: 'first', marks: { G: true, A: true, B: false } },
  { id: 'last', marks: { G: true, A: false, B: true } },
];

describe('Disjunctive judgment', () => {
  it('locates the two witnesses and preserves them under exchange of members', () => {
    expect(reflectDivision(division, sample)).toMatchObject({
      status: 'fits-sample', witnesses: { leftOnly: ['first'], rightOnly: ['last'] },
    });
    expect(reflectDivision({ ...division, members: ['B', 'A'] }, sample)).toMatchObject({
      status: 'fits-sample', witnesses: { leftOnly: ['last'], rightOnly: ['first'] },
    });
  });

  it('detects both consequences of identifying the extremes', () => {
    const repeated: Division = { ...division, members: ['A', 'A'] };
    expect(reflectDivision(repeated, sample)).toMatchObject({
      remainders: { afterLeft: ['last'], afterRight: ['last'] },
      status: 'refuted', objections: { coincident: true, overlap: ['first'], uncovered: ['last'] },
    });
    expect(reflectDivision(repeated, []).objections.coincident).toBe(true);
  });

  it.each([
    [{ G: true, A: true, B: true }, 'overlap'],
    [{ G: true, A: false, B: false }, 'uncovered'],
    [{ G: false, A: true, B: null }, 'outside'],
    [{ G: null, A: true, B: true }, 'overlap'],
  ] as const)('records the violated condition for %o', (marks, condition) => {
    const report = reflectDivision(division, [...sample, { id: 'other', marks }]);
    expect(report.status).toBe('refuted');
    expect(report.objections[condition]).toEqual(['other']);
  });

  it('leaves absent evidence open, even if every known mark fits', () => {
    expect(reflectDivision(division, []).status).toBe('open');
    expect(reflectDivision(division, sample.slice(0, 1)).status).toBe('open');
    const report = reflectDivision(division, [
      ...sample, { id: 'partial', marks: { G: true, A: false, B: null } },
      { id: 'absent', marks: { A: false, B: false } },
    ]);
    expect(report).toMatchObject({
      status: 'open', unknown: ['partial', 'absent'], objections: { uncovered: [] },
      remainders: { afterLeft: ['last', 'partial'], afterRight: ['first'] },
      witnesses: { rightOnly: ['last'] },
    });
  });

  it('requires a unique location for each observation', () => {
    expect(() => reflectDivision(division, [...sample, sample[0]])).toThrow('Duplicate observation');
  });
});

const goal = { id: 'cases', type: 'review', description: 'Examine the division' };
const step = { goalId: goal.id, stepId: 'test' };
function boot() {
  return new RootAgent({
    intent: { kind: 'taw.intent', payload: { goal } },
    context: {
      id: 'test', timestamp: new Date().toISOString(), goal, facts: [],
      schema: { id: 'cases', fieldCount: 0, requiredFields: [], optionalFields: [] },
    },
  });
}
function turn(ok: boolean, output: unknown) {
  return {
    act: { kind: 'taw.act' as const, payload: { ...step, action: 'Apply the conditional rule' } },
    result: { kind: 'taw.result' as const, payload: { ...step, ok, output } },
  };
}
const review = reviewDivision('test.review', 'reviewer');
const study: CaseStudy = {
  genus: division.genus, respect: division.respect, observationRef: 'sample',
  observations: sample,
  derivations: [{ members: ['A', 'B'], dataRef: 'rule', description: 'Cases A and B imply G.' }],
};

describe('Agent review of the method', () => {
  it('keeps a successful action and a reflective objection together for the next turn', async () => {
    const agent = boot();
    const output: CaseStudy = {
      ...study,
      derivations: [...study.derivations, { members: ['A', 'A'], dataRef: 'rule', description: 'A implies G.' }],
    };
    const { view } = await agent.step(() => turn(true, output), { review });
    expect(view).toMatchObject({
      status: 'hypothesis', claim: { context: { ok: true }, statement: expect.stringContaining('defective') },
      provenance: { origin: 'reflective' },
    });
    expect(view?.provenance.evidence[1].metadata?.report.objections.uncovered).toEqual(['last']);
    await agent.step(({ state }) => {
      expect(state.lastView).toEqual(view);
      expect(state.context.facts).toEqual([]);
      return {};
    });
  });

  it('withholds a claim of necessity when both members fit the sample', async () => {
    const { view } = await boot().step(() => turn(true, study), { review });
    expect(view?.claim.statement).toContain('remains open');
  });

  it('cannot turn a failed check or an empty derivation list into a counterexample', async () => {
    const agent = boot();
    await expect(agent.step(() => turn(false, study), { review })).rejects.toThrow('completed derivations');
    await expect(agent.step(() => turn(true, { ...study, derivations: [] }), { review })).rejects.toThrow();
    expect(agent.getState().lastView).toBeUndefined();
  });
});
