import {
  parseRootAgentAbsorbRequest,
  parseRootAgentBootEnvelope,
  parseRootAgentKernelTurn,
  parseRootAgentLoopTurn,
  type RootAgentAbsorbResult,
  type RootAgentAbsorbRequest,
  type RootAgentKernelTurn,
  type RootAgentLoopTurn,
} from './envelope';

import {
  TawActEventSchema,
  TawIntentEventSchema,
  TawPlanEventSchema,
  TawResultEventSchema,
  type TawIntentEvent,
} from '../schema/taw';

import { absorb as defaultAbsorb } from './absorb';
import { reviewTurn, type AgentReviewer } from './review';
import type { AgentView } from '../schema/agent-view';
import type { RootAgentAbsorber, RootAgentState, RootAgentTurnExecutor } from './types';

export class RootAgent {
  private state: RootAgentState;

  constructor(boot: unknown) {
    const parsedBoot = parseRootAgentBootEnvelope(boot);

    // Normalize intent into Task's Zod v3 schema/type.
    const intent: TawIntentEvent = TawIntentEventSchema.parse(parsedBoot.intent);

    this.state = {
      boot: parsedBoot,
      context: parsedBoot.context,
      intent,
      syscalls: parsedBoot.syscalls,
      planPromptText: parsedBoot.planPromptText,
    };
  }

  getState(): RootAgentState {
    return this.state;
  }

  /**
   * Executes one agent turn and validates the emitted turn artifact.
   */
  async turn(executor: RootAgentTurnExecutor): Promise<RootAgentLoopTurn | RootAgentKernelTurn> {
    const out = await executor({ state: this.state });

    const plan = out.plan ? TawPlanEventSchema.parse(out.plan) : undefined;
    const act = out.act ? TawActEventSchema.parse(out.act) : undefined;
    const result = out.result ? TawResultEventSchema.parse(out.result) : undefined;

    const candidate: RootAgentLoopTurn = {
      meta: out.meta,
      context: this.state.context,
      intent: this.state.intent,
      plan,
      act,
      result,
      traceDelta: out.traceDelta ?? [],
    };

    if (out.kernelTurn?.kernelResult) {
      return parseRootAgentKernelTurn({
        ...candidate,
        kernelResult: out.kernelTurn.kernelResult,
      });
    }

    return parseRootAgentLoopTurn(candidate);
  }

  /**
   * Commit an optional review alongside the absorbed context for the next turn.
   */
  async step(
    executor: RootAgentTurnExecutor,
    opts?: {
      review?: AgentReviewer;
      absorber?: RootAgentAbsorber;
      absorbRequest?: Omit<RootAgentAbsorbRequest, 'previous' | 'traceDelta'>;
    },
  ): Promise<{
    turn: RootAgentLoopTurn | RootAgentKernelTurn;
    absorb: RootAgentAbsorbResult;
    view?: AgentView;
  }> {
    const previous = this.state;
    const turn = await this.turn(executor);
    const view = opts?.review ? await reviewTurn(turn, opts.review) : undefined;

    if (view && this.state !== previous) {
      throw new Error('Agent advanced while the review was pending');
    }
    const absorbReq: RootAgentAbsorbRequest = parseRootAgentAbsorbRequest({
      ...opts?.absorbRequest,
      previous: this.state.context,
      traceDelta: turn.traceDelta,
    });

    const absorber = opts?.absorber ?? defaultAbsorb;
    const absorbResult = await absorber(absorbReq);

    if (view && this.state !== previous) {
      throw new Error('Agent advanced while absorbing the reviewed turn');
    }
    this.state = {
      ...this.state,
      context: absorbResult.next,
      ...(view && { lastView: view }),
    };

    return { turn, absorb: absorbResult, ...(view && { view }) };
  }
}
