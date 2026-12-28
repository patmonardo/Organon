/**
 * Model defines SDSL over Logic's GDSL, including record validation,
 * Form MVC and Agent MVC. Import React renderers separately from ./react.
 */

export { applicationEntries } from './application-entries';
export * from './specification';
export * from './root-shapes';
export * from './formdb';

// Core SDSL (semantic modeling)
export {
  defineModel,
  DataModel,
  DataView,
  type DataModelConfig,
  type MeasureDefinition,
  type DimensionDefinition,
  type JoinDefinition,
  type ViewQuery,
  type ViewSpec,
  type FilterDefinition,
  type ViewParameter,
  sum,
  count,
  avg,
  dimension,
} from '../data/sdsl';

// Form MVC Core (Client of Form Processor)
export * from './record';
export * from './record-design';
export * from './idea';
export * from './record-context';
export * from './task-snapshot';
export * from './form-reflection';
export * from './form-preview';
export * from './agent.generated';
export type { AgentResult } from './agent-operation';
export * from './shell-component';
export * from './analytics-gql';
export * from './analytics-sml';
export * from './task-context';
export * from './form-model';
export * from './form-view';
export * from './form-controller';

// Agent MVC Core (Root Synthesis - Universal Speaker)
// The Agent is the Root Meaning of MVC - it speaks GDSL and Every SDSL
export * from './agent-model';
export * from './agent-view';
export * from './agent-controller';
export * from './agent-adapter';

// Fact trace bridge (Logic → Agent Context)
export * from './fact-trace';

// Logical model/view trace (SDSL Model/View → FactTrace)
export * from './logical-model-trace';

// Essence → View → Agent helpers
export * from './essence-to-agent';

// Middleware primitives (event stream → agent outputs)
export * from './agent-bus';
export * from './agent-runtime';

// RealityPipe primitives (internal middleware)
export * from './reality-pipe';

// Terminology (transcendentally located)
export * from './terminology';

// TAW surface (moment of concept)
export * from './taw';
export * from './taw-schema';

// Algorithm-first core
export * from './runtime-algorithms';

// Types and adapters (Universal adapter interface)
export * from './types';
export * from './adapter';

// DataFrame authoring is independent of Studio and the Kernel transport.
export * as DF from './dataframe';
export * as BF from './baseframe';
export * as MF from './metaframe';
export * as LF from './logicframe';
export * as GF from './graphframe';
export * as HOL from './hol';
