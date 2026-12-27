import { z } from 'zod';
import { GdsGraphFrameCallSchema } from './graphframe';
import * as DataFrame from './dataframe';
import * as BaseFrame from './baseframe';
import * as MetaFrame from './metaframe';
import * as LogicFrame from './logicframe';
import * as GraphFrame from './graphframe-collect';

export const GdsDataFrameCollectSchema = DataFrame.Collect.call;
export type GdsDataFrameCollect = z.infer<typeof GdsDataFrameCollectSchema>;
export const GdsBaseFrameCollectSchema = BaseFrame.Collect.call;
export type GdsBaseFrameCollect = z.infer<typeof GdsBaseFrameCollectSchema>;
export const GdsMetaFrameCollectSchema = MetaFrame.Collect.call;
export type GdsMetaFrameCollect = z.infer<typeof GdsMetaFrameCollectSchema>;
export const GdsLogicFrameCollectSchema = LogicFrame.Collect.call;
export type GdsLogicFrameCollect = z.infer<typeof GdsLogicFrameCollectSchema>;
export const GdsGraphFrameCollectSchema = GraphFrame.Collect.call;
export type GdsGraphFrameCollect = z.infer<typeof GdsGraphFrameCollectSchema>;

// The Agent generator uses the keys as method groups and Rust module names.
// The call schema supplies the wire name. Dataset administration stays separate.
export const GdsCollectionsOperations = {
  dataframe: DataFrame.Collect,
  baseframe: BaseFrame.Collect,
  metaframe: MetaFrame.Collect,
  logicframe: LogicFrame.Collect,
  graphframe: GraphFrame.Collect,
} as const;

export const GdsLanguageOperations = LogicFrame.Language;
export const GdsCorpusOperations = LogicFrame.Corpus;

export const GdsComponentOperations = [
  { frame: 'logicframe', name: 'language', methods: Object.entries(GdsLanguageOperations) },
  { frame: 'logicframe', name: 'corpus', methods: Object.entries(GdsCorpusOperations) },
] as const;

export const GdsDirectCollectionCalls = [
  ...Object.values(GdsCollectionsOperations).map(op => op.call),
  ...GdsComponentOperations.flatMap(({ methods }) => methods.map(([, op]) => op.call)),
];

export const GdsCollectionsCallSchema = z.union([
  ...GdsDirectCollectionCalls,
  GdsGraphFrameCallSchema,
]);
export type GdsCollectionsCall = z.infer<typeof GdsCollectionsCallSchema>;
