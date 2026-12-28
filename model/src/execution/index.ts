export { ApplicationHost, type ResidentApplication, type ApplicationStatus } from './application-host';
export { applicationDirectory } from './application-directory';
export { collect as collectLogicFrame } from './logicframe';
export { collect as collectGraphFrame } from './graphframe';
export { collectMetaFrame } from './metaframe';
export { collectBaseFrame } from './baseframe';
export { collectFrame } from './dataframe';

// SQL generation. Applications supply their own database connections.
export { SqlEngine, type SqlQuery } from './sql-engine';

// Semantic hydrator (bridges execution results to forms)
export {
  SemanticHydrator,
  type SemanticDataService,
  type ExecutionOptions,
  type ExecutionResult,
  type SemanticResult,
  type HydratorContext,
  type HydratorSpec,
  type HydratorSnapshot,
  type RowLike,
  type FormBinding,
  type CollectionBinding,
  type MetricBinding,
} from './semantic-hydrator';
