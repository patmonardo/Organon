import type { ContextDocument } from '../schema/context-document';
import type { AgentView } from '../schema/agent-view';
import type { TraceEvent } from '../schema/trace';
import type {
  RootAgentAbsorbRequest,
  RootAgentAbsorbResult,
  RootAgentBootEnvelope,
  RootAgentKernelTurn,
  RootAgentLoopTurn,
} from './envelope';

import type { TawActEvent, TawIntentEvent, TawPlanEvent, TawResultEvent } from '../schema/taw';

export type RootAgentState = {
  /** Latest reviewed judgment, separate from the observations in context. */
  lastView?: AgentView;
  boot: RootAgentBootEnvelope;
  context: ContextDocument;
  intent: TawIntentEvent;
  syscalls?: RootAgentBootEnvelope['syscalls'];
  planPromptText?: string;
};

export type RootAgentTurnInput = {
  state: RootAgentState;
  meta?: RootAgentBootEnvelope['meta'];
};

export type RootAgentTurnOutput = {
  plan?: TawPlanEvent;
  act?: TawActEvent;
  result?: TawResultEvent;
  traceDelta?: TraceEvent[];
  kernelTurn?: Pick<RootAgentKernelTurn, 'kernelResult'>;
  meta?: RootAgentLoopTurn['meta'];
};

export type RootAgentTurnExecutor = (input: RootAgentTurnInput) => Promise<RootAgentTurnOutput> | RootAgentTurnOutput;

export type RootAgentAbsorber = (
  request: RootAgentAbsorbRequest,
) => Promise<RootAgentAbsorbResult> | RootAgentAbsorbResult;
