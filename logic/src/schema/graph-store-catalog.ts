import { z } from 'zod';

import { GdsGraphNameSchema, gdsApplicationBase } from './common';
import { FormGraphCommands, GraphFrameCommands } from './graphframe';

// Compatibility schemas for recordings and older clients.
export const GdsGraphStoreCatalogFacadeSchema = z.literal(
  'graph_store_catalog',
);
export type GdsGraphStoreCatalogFacade = z.infer<
  typeof GdsGraphStoreCatalogFacadeSchema
>;

const GraphStoreCatalogBase = gdsApplicationBase(
  GdsGraphStoreCatalogFacadeSchema,
);

export const GraphExistsCallSchema = GraphStoreCatalogBase.extend(FormGraphCommands.graphExists.shape);
export const ListGraphsCallSchema = GraphStoreCatalogBase.extend(FormGraphCommands.listGraphs.shape);
export const GraphMemoryUsageCallSchema = GraphStoreCatalogBase.extend(FormGraphCommands.graphMemoryUsage.shape);
export const DropGraphCallSchema = GraphStoreCatalogBase.extend(FormGraphCommands.dropGraph.shape);
export const DropGraphsCallSchema = GraphStoreCatalogBase.extend(FormGraphCommands.dropGraphs.shape);
export const DropNodePropertiesCallSchema = GraphStoreCatalogBase.extend(GraphFrameCommands.dropNodeProperties.shape);
export const DropRelationshipsCallSchema = GraphStoreCatalogBase.extend(GraphFrameCommands.dropRelationships.shape);
export const DropGraphPropertyCallSchema = GraphStoreCatalogBase.extend(GraphFrameCommands.dropGraphProperty.shape);
export const StreamGraphPropertyCallSchema = GraphStoreCatalogBase.extend(GraphFrameCommands.streamGraphProperty.shape);

export const StreamNodePropertiesCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('streamNodeProperties'),
  graphName: GdsGraphNameSchema,
  /** Optional node label filter. When empty, streams across all nodes. */
  nodeLabels: z.array(z.string().min(1)).optional(),
  /** If true, include node label names in each row. */
  listNodeLabels: z.boolean().optional(),
  nodeProperties: z.array(z.string().min(1)).optional(),
});

export const StreamRelationshipPropertiesCallSchema =
  GraphStoreCatalogBase.extend({
    op: z.literal('streamRelationshipProperties'),
    graphName: GdsGraphNameSchema,
    /** Optional relationship type filter. When empty, streams across all relationship types. */
    relationshipTypes: z.array(z.string().min(1)).optional(),
    relationshipProperties: z.array(z.string().min(1)).optional(),
  });

export const StreamRelationshipsCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('streamRelationships'),
  graphName: GdsGraphNameSchema,
  relationshipTypes: z.array(z.string().min(1)).optional(),
});

export const GenerateGraphCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('generateGraph'),
  generationConfig: z.unknown(),
});

export const GenerateGraphStatsCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('generateGraphStats'),
  graphName: GdsGraphNameSchema,
  nodeCount: z.number().int().nonnegative(),
  averageDegree: z.number().int().nonnegative(),
  configuration: z.record(z.string(), z.unknown()).optional(),
});

export const ExportToCsvEstimateCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('exportToCsvEstimate'),
  graphName: GdsGraphNameSchema,
});

export const SubGraphProjectCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('subGraphProject'),
  graphName: GdsGraphNameSchema,
  originGraphName: GdsGraphNameSchema,
  nodeFilter: z.string().min(1),
  relationshipFilter: z.string().min(1),
  configuration: z.record(z.string(), z.unknown()).optional(),
});

export const SampleRandomWalkWithRestartsCallSchema =
  GraphStoreCatalogBase.extend({
    op: z.literal('sampleRandomWalkWithRestarts'),
    graphName: GdsGraphNameSchema,
    originGraphName: GdsGraphNameSchema,
    configuration: z.record(z.string(), z.unknown()).optional(),
  });

export const SampleCommonNeighbourAwareRandomWalkCallSchema =
  GraphStoreCatalogBase.extend({
    op: z.literal('sampleCommonNeighbourAwareRandomWalk'),
    graphName: GdsGraphNameSchema,
    originGraphName: GdsGraphNameSchema,
    configuration: z.record(z.string(), z.unknown()).optional(),
  });

export const EstimateCommonNeighbourAwareRandomWalkCallSchema =
  GraphStoreCatalogBase.extend({
    op: z.literal('estimateCommonNeighbourAwareRandomWalk'),
    graphName: GdsGraphNameSchema,
    configuration: z.record(z.string(), z.unknown()).optional(),
  });

export const EstimateNativeProjectCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('estimateNativeProject'),
  projectionConfig: z.unknown(),
});

export const CypherProjectCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('cypherProject'),
  graphName: GdsGraphNameSchema,
  nodeQuery: z.string().min(1),
  relationshipQuery: z.string().min(1),
  configuration: z.record(z.string(), z.unknown()).optional(),
});

export const EstimateCypherProjectCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('estimateCypherProject'),
  nodeQuery: z.string().min(1),
  relationshipQuery: z.string().min(1),
  configuration: z.record(z.string(), z.unknown()).optional(),
});

export const MutateLabelCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('mutateLabel'),
  graphName: GdsGraphNameSchema,
  nodeLabel: z.string().min(1),
  mutateLabelConfig: z.record(z.string(), z.unknown()),
});

export const SampleGraphCallSchema = GraphStoreCatalogBase.extend({
  op: z.literal('sampleGraph'),
  graphName: GdsGraphNameSchema,
  samplingConfig: z.unknown(),
});

/**
 * Canonical union for graph_store_catalog calls.
 */
export const GdsGraphStoreCatalogCallSchema = z.discriminatedUnion('op', [
  GraphExistsCallSchema,
  ListGraphsCallSchema,
  GraphMemoryUsageCallSchema,
  DropGraphCallSchema,
  DropGraphsCallSchema,
  DropNodePropertiesCallSchema,
  DropRelationshipsCallSchema,
  DropGraphPropertyCallSchema,
  StreamGraphPropertyCallSchema,
  StreamNodePropertiesCallSchema,
  StreamRelationshipPropertiesCallSchema,
  StreamRelationshipsCallSchema,
  GenerateGraphCallSchema,
  GenerateGraphStatsCallSchema,
  ExportToCsvEstimateCallSchema,
  SubGraphProjectCallSchema,
  SampleRandomWalkWithRestartsCallSchema,
  SampleCommonNeighbourAwareRandomWalkCallSchema,
  EstimateCommonNeighbourAwareRandomWalkCallSchema,
  EstimateNativeProjectCallSchema,
  CypherProjectCallSchema,
  EstimateCypherProjectCallSchema,
  MutateLabelCallSchema,
  SampleGraphCallSchema,
]);
export type GdsGraphStoreCatalogCall = z.infer<
  typeof GdsGraphStoreCatalogCallSchema
>;
