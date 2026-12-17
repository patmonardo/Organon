import { describe, expect, it, vi } from 'vitest';
import { RootAgent } from '../src/agent/RootAgent';
import { KnowledgeUnitSchema } from '../src/schema/knowledge';
import type { AgentReview } from '../src/schema/agent-view';

const goal = { id: 'examples', type: 'editorial', description: 'Recover the named pairs' };
function boot() {
  return new RootAgent({
    intent: { kind: 'taw.intent', correlationId: 'run-1', payload: { goal } },
    context: {
      id: 'draft', timestamp: new Date().toISOString(), goal, facts: [],
      schema: { id: 'relations', fieldCount: 0, requiredFields: [], optionalFields: [] },
    },
  });
}

const step = { goalId: goal.id, stepId: 'extract' };
const act = { kind: 'taw.act' as const, payload: { ...step, action: 'join by kind' } };
const result = { kind: 'taw.result' as const, payload: { ...step, ok: true, output: ['candidate'] } };
const judgment: AgentReview = {
  id: 'review-1',
  reviewerId: 'editor',
  modelRef: 'selected examples',
  statement: 'The join overstates the evidence.',
  rationale: 'A permitted pair need not occur among the examples.',
  evidence: [{ id: 'counterexample', dataRef: 'examples#pairs', description: 'An extra pair' }],
  affected: 'Readers',
  consequence: 'A reader could misattribute the additional pair.',
  proposedMethod: 'read the examples',
};

describe('RootAgent review', () => {
  it('keeps a reasoned proposal separate from observation, success and adoption', async () => {
    const agent = boot();
    const { view, absorb } = await agent.step(() => ({
      act, result, traceDelta: [{ kind: 'candidate', payload: 'pair' }],
    }), {
      review: async turn => {
        expect(turn.result.payload.output).toEqual(['candidate']);
        return judgment;
      },
    });

    expect(KnowledgeUnitSchema.parse(view)).toMatchObject({
      status: 'hypothesis',
      claim: { context: {
        contextId: 'draft', correlationId: 'run-1', ...step, ok: true, action: 'join by kind',
        affected: judgment.affected, consequence: judgment.consequence,
      } },
      justification: { modelRefs: [judgment.modelRef], rationale: judgment.rationale },
      provenance: { origin: 'reflective', agentId: 'editor', evidence: judgment.evidence },
    });
    expect(absorb.next.facts.map(f => f.type)).toEqual(['candidate']);
    const next = await agent.step(({ state }) => {
      expect(state.lastView?.claim.context.proposedMethod).toBe('read the examples');
      expect(state.intent.payload.goal).toEqual(goal);
      return {};
    });
    expect(next.view).toBeUndefined();
    expect(next.turn.act).toBeUndefined();
    expect(agent.getState().lastView).toEqual(view);
  });

  it.each([
    { act },
    { result },
    { act, result: { ...result, payload: { ...result.payload, goalId: 'other' } } },
    { act, result: { ...result, payload: { ...result.payload, stepId: 'other' } } },
    { act, result: { ...result, correlationId: 'other' } },
  ])('rejects incomplete or mismatched turns before review %#', async turn => {
    const review = vi.fn(() => judgment);
    await expect(boot().step(() => turn, { review })).rejects.toThrow('Review');
    expect(review).not.toHaveBeenCalled();
  });

  it.each([
    { evidence: [] }, { rationale: ' ' }, { modelRef: '' }, { affected: '' }, { consequence: '' },
  ])('leaves the prior context intact when grounds are missing %#', async invalid => {
    const agent = boot();
    const before = agent.getState();
    await expect(agent.step(() => ({ act, result }), {
      review: () => ({ ...judgment, ...invalid }),
    })).rejects.toThrow();
    expect(agent.getState()).toBe(before);
  });

  it('can review a failed act and withhold a proposal', async () => {
    const { view } = await boot().step(() => ({
      act, result: { ...result, payload: { ...step, ok: false } },
    }), { review: () => ({ ...judgment, proposedMethod: undefined }) });
    expect(view?.claim.context.ok).toBe(false);
    expect(view?.claim.context.proposedMethod).toBeUndefined();
  });

  it('does not attach a delayed judgment to a newer context', async () => {
    const agent = boot();
    const pending = agent.step(() => ({ act, result }), {
      review: async () => {
        await agent.step(() => ({ traceDelta: [{ kind: 'correction' }] }));
        return judgment;
      },
    });
    await expect(pending).rejects.toThrow('Agent advanced');
    expect(agent.getState().lastView).toBeUndefined();
    expect(agent.getState().context.facts.map(f => f.type)).toEqual(['correction']);
  });

  it('commits neither the View nor the context when absorption fails', async () => {
    const agent = boot();
    const before = agent.getState();
    await expect(agent.step(() => ({ act, result }), {
      review: () => judgment,
      absorber: () => { throw new Error('absorption failed'); },
    })).rejects.toThrow('absorption failed');
    expect(agent.getState()).toBe(before);
  });
});
