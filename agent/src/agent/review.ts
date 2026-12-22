import { AgentReviewSchema, AgentViewSchema, type AgentReview } from '../schema/agent-view';
import type { TawActEvent, TawResultEvent } from '../schema/taw';
import type { RootAgentKernelTurn, RootAgentLoopTurn } from './envelope';

type CompletedTurn = (RootAgentLoopTurn | RootAgentKernelTurn) & {
  act: TawActEvent;
  result: TawResultEvent;
};

export type AgentReviewer = (turn: CompletedTurn) => AgentReview | Promise<AgentReview>;

/** A review concerns one action already taken. It cannot authorize another. */
export async function reviewTurn(turn: RootAgentLoopTurn | RootAgentKernelTurn, review: AgentReviewer) {
  const { act, result, intent, context } = turn;
  if (!act || !result) throw new Error('Review requires an action and its result');
  const goalId = intent.payload.goal.id;
  const { action, stepId } = act.payload;
  const { ok } = result.payload;
  const contextId = context.id;
  if (
    act.payload.goalId !== goalId ||
    result.payload.goalId !== goalId ||
    (context.goal && context.goal.id !== goalId) ||
    result.payload.stepId !== stepId
  ) {
    throw new Error('Review requires the same goal and step');
  }
  const correlations = [intent.correlationId, act.correlationId, result.correlationId]
    .filter(id => id !== undefined);
  if (new Set(correlations).size > 1) throw new Error('Review spans different workflow runs');

  const { id, reviewerId, modelRef, statement, rationale, evidence, ...consequences } =
    AgentReviewSchema.parse(await review({ ...turn, act, result }));
  return AgentViewSchema.parse({
    id,
    status: 'hypothesis',
    claim: {
      id: `${id}.claim`,
      statement,
      context: {
        goalId,
        contextId,
        correlationId: correlations[0],
        action,
        stepId,
        ok,
        ...consequences,
      },
    },
    justification: { id: `${id}.reason`, modelRefs: [modelRef], rationale },
    provenance: { id: `${id}.source`, origin: 'reflective', agentId: reviewerId, evidence },
  });
}
