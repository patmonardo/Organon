import { z } from 'zod';
import { GdsGraphNameSchema as name, gdsApplicationBase } from './common';

const key = z.string().trim().min(1);
const columns = z.array(key).min(1);
const filter = z.array(key).optional();
const named = z.object({ graphName: name });
const strict = z.boolean().optional();
const sample = z.object({
  sampleNodeCount: z.number().int().positive().optional(),
  sampleRatio: z.number().positive().max(1).optional(),
  seed: z.number().int().nonnegative().optional(),
});

export const GraphSnapshotSchema = z.object({
  nodes: z.array(z.number().int()).min(1),
  relationships: z.array(z.object({
    type: key, source: z.number().int(), target: z.number().int(),
    properties: z.record(z.string(), z.unknown()).optional(),
  }).catchall(z.unknown())).optional(),
  nodeProperties: z.record(z.string(), z.array(z.unknown())).optional(),
}).catchall(z.unknown());

// GraphFrame commands are independent of the Agent, database and transport.
// Collections adds that scope when invoking the Kernel.
export const GraphFrameCommands = {
  graphPut: named.extend({ op: z.literal('graphPut'), snapshot: GraphSnapshotSchema }),
  generateGraph: z.object({
    op: z.literal('generateGraph'),
    generationConfig: z.object({
      graphName: name.optional(), nodeCount: z.number().int().positive().optional(),
      nodeLabels: filter, directed: z.boolean().optional(), inverseIndexed: z.boolean().optional(),
      seed: sample.shape.seed,
      relationships: z.array(z.object({
        relationshipType: key, probability: z.number().min(0).max(1).optional(),
      })).optional(),
    }),
  }),
  sampleGraph: named.extend({
    op: z.literal('sampleGraph'), samplingConfig: sample.extend({ sampledGraphName: name.optional() }).optional(),
  }),
  subGraphProject: named.extend({
    op: z.literal('subGraphProject'), originGraphName: name, nodeFilter: key, relationshipFilter: key,
    configuration: sample.optional(),
  }),
  // This inherited operation publishes a projection even though its name says estimate.
  estimateNativeProject: z.object({
    op: z.literal('estimateNativeProject'),
    projectionConfig: named.extend({
      sourceGraphName: name.optional(), nodeLabels: filter, relationshipTypes: filter,
      nodeProperties: filter, relationshipProperties: filter, weightProperty: key.optional(),
      relationshipPropertySelectors: z.record(key, key).optional(), fictitiousLoading: z.boolean().optional(),
    }),
  }),
  estimateCommonNeighbourAwareRandomWalk: named.extend({
    op: z.literal('estimateCommonNeighbourAwareRandomWalk'),
    configuration: z.record(z.string(), z.unknown()).optional(),
  }),
  streamGraphProperty: named.extend({ op: z.literal('streamGraphProperty'), graphProperty: key }),
  streamNodeProperties: named.extend({
    op: z.literal('streamNodeProperties'), nodeProperties: columns,
    nodeLabels: filter, listNodeLabels: z.boolean().optional(),
  }),
  streamRelationshipProperties: named.extend({
    op: z.literal('streamRelationshipProperties'), relationshipProperties: columns, relationshipTypes: filter,
  }),
  streamRelationships: named.extend({ op: z.literal('streamRelationships'), relationshipTypes: filter }),
  dropNodeProperties: named.extend({ op: z.literal('dropNodeProperties'), nodeProperties: columns, failIfMissing: strict }),
  dropGraphProperty: named.extend({ op: z.literal('dropGraphProperty'), graphProperty: key, failIfMissing: strict }),
  dropRelationships: named.extend({ op: z.literal('dropRelationships'), relationshipType: key }),
  // The current Kernel reports counts for these commands.
  mutateLabel: named.extend({
    op: z.literal('mutateLabel'), nodeLabel: key, mutateLabelConfig: z.object({ nodeFilter: key }),
  }),
  writeNodeProperties: named.extend({ op: z.literal('writeNodeProperties'), nodeProperties: columns, nodeLabels: filter }),
  writeRelationshipProperties: named.extend({
    op: z.literal('writeRelationshipProperties'), relationshipProperties: columns,
  }),
  writeRelationships: named.extend({ op: z.literal('writeRelationships'), relationshipType: key }),
  writeNodeLabel: named.extend({ op: z.literal('writeNodeLabel'), nodeLabels: columns }),
} as const;

const { graphPut, ...graphOperations } = GraphFrameCommands;
export const GraphFrameCommandSchema = z.discriminatedUnion('op', [graphPut, ...Object.values(graphOperations)]);
export type GraphFrameCommand = z.infer<typeof GraphFrameCommandSchema>;
export const GdsGraphFrameCallSchema = gdsApplicationBase(z.literal('collections')).and(GraphFrameCommandSchema);

export const FormGraphCommands = {
  graphExists: named.extend({ op: z.literal('graphExists') }),
  listGraphs: z.object({
    op: z.literal('listGraphs'), graphName: name.optional(), includeDegreeDistribution: z.boolean().optional(),
  }),
  graphMemoryUsage: named.extend({ op: z.literal('graphMemoryUsage') }),
  dropGraph: named.extend({ op: z.literal('dropGraph'), failIfMissing: strict }),
  dropGraphs: z.object({ op: z.literal('dropGraphs'), graphNames: z.array(name).min(1), failIfMissing: strict }),
} as const;
const { listGraphs, ...catalogOperations } = FormGraphCommands;
export const FormGraphCommandSchema = z.discriminatedUnion('op', [listGraphs, ...Object.values(catalogOperations)]);
export type FormGraphCommand = z.infer<typeof FormGraphCommandSchema>;
export const GdsFormGraphCallSchema = gdsApplicationBase(z.literal('form_eval')).and(FormGraphCommandSchema);
