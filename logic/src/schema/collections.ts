import { z } from 'zod';
import { collectionOperation } from './collection-operation';
import { ComponentMoments, FrameComponentSchema, Oculus } from './oculus';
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

// Collect a Component's declarations, or check and query one supplied Object table.
// The registered operation selects the owner. A program cannot select a folder.
const momentName = z.enum(ComponentMoments);
export const ComponentProgram = z.strictObject({
  moment: momentName.optional(),
  table: DataFrame.name.optional(),
  field: DataFrame.name.optional(),
  input: DataFrame.Program.optional(),
}).refine(p => !p.input || !!p.table, 'Inline data needs a Component table');
const axis = z.tuple([DataFrame.name, DataFrame.name, DataFrame.name]);
export const ComponentResult = FrameComponentSchema.safeExtend({
  coordinate: z.string().regex(/^[AUM]{2}$/),
  frameAxis: axis,
  componentAxis: axis,
  moments: z.array(z.object({
    name: momentName,
    coordinate: z.string().regex(/^[AUM]{3}$/),
    question: z.string().min(1),
    tables: z.array(DataFrame.name),
  })).min(1).max(3),
  data: DataFrame.Result.optional(),
});

function componentCollect<const N extends string>(name: N) {
  return collectionOperation(`${name}.collect`, ComponentProgram, ComponentResult);
}

const { a: bf, u: mf, m: lf } = Oculus;
export const GdsComponentCollectors = {
  node: componentCollect(bf.logic.a), link: componentCollect(bf.logic.u), path: componentCollect(bf.logic.m),
  model: componentCollect(mf.logic.a), feature: componentCollect(mf.logic.u), plan: componentCollect(mf.logic.m),
  corpus: componentCollect(lf.logic.a), language: componentCollect(lf.logic.u), logic: componentCollect(lf.logic.m),
} as const;

export const GdsComponentOperations = [
  ...Object.values(bf.logic).map(name => ({ frame: 'baseframe', name,
    methods: Object.entries({ collect: GdsComponentCollectors[name] }) })),
  ...Object.values(mf.logic).map(name => ({ frame: 'metaframe', name,
    methods: Object.entries({ collect: GdsComponentCollectors[name] }) })),
  { frame: 'logicframe', name: 'corpus', methods: Object.entries({ collect: GdsComponentCollectors.corpus, ...GdsCorpusOperations }) },
  { frame: 'logicframe', name: 'language', methods: Object.entries({ collect: GdsComponentCollectors.language, ...GdsLanguageOperations }) },
  { frame: 'logicframe', name: 'logic', methods: Object.entries({ collect: GdsComponentCollectors.logic }) },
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
