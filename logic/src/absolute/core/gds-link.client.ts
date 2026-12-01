import { z } from 'zod';

import type { KernelPort } from './kernel-port';
import { AlgorithmModeSchema, type AlgorithmMode } from '@schema/algorithms';
import {
  GdsFormEvalEvaluateDataSchema,
  GdsFormEvalEvaluateData,
} from '@schema/program';

/**
 * Absolute / Form (Logic)
 *
 * This is the **pure TS** “rich API” over the GDS Link (GDS-L) application facades.
 *
 * - The **transport** is provided (e.g. `KernelPort` bound to TSJSON/NAPI).
 * - The **Form** is constructed here as a typed Application Form.
 * - The **Given** returns as handle-first data (GraphStore/Intuition refs + proof/meta).
 */

export type AbsoluteFormSession = {
  user: { username: string; isAdmin?: boolean };
  databaseId: string;
};

type ApplicationCall = { facade: string; op: string } & Record<string, unknown>;

async function invokeApplicationCall(
  port: KernelPort,
  call: ApplicationCall,
): Promise<unknown> {
  const modelId = `gds.${call.facade}.${call.op}`;
  const result = await port.run({ model: { id: modelId }, input: call });
  if (result.ok) return result.output;
  throw new Error(
    typeof (result as any)?.error?.message === 'string'
      ? (result as any).error.message
      : 'GDS call failed',
  );
}

// --- Response schemas (typed “Given” / Intuition payloads) ---

export const GraphStoreCatalogEntrySchema = z.object({
  name: z.string().min(1),
  nodeCount: z.number().int().nonnegative(),
  relationshipCount: z.number().int().nonnegative(),
  // JSON object where keys are degrees (stringified ints) and values are counts.
  degreeDistribution: z
    .record(z.string(), z.number().int().nonnegative())
    .optional(),
});
export type GraphStoreCatalogEntry = z.infer<
  typeof GraphStoreCatalogEntrySchema
>;

export const ListGraphsDataSchema = z.object({
  entries: z.array(GraphStoreCatalogEntrySchema),
});
export type ListGraphsData = z.infer<typeof ListGraphsDataSchema>;

export const GraphExistsDataSchema = z.object({
  graphName: z.string().min(1),
  exists: z.boolean(),
});
export type GraphExistsData = z.infer<typeof GraphExistsDataSchema>;

export const GraphMemoryUsageDataSchema = z.object({
  graphName: z.string().min(1),
  memoryUsage: z.string(),
  sizeInBytes: z.number().int().nonnegative(),
  nodeCount: z.number().int().nonnegative(),
  relationshipCount: z.number().int().nonnegative(),
});
export type GraphMemoryUsageData = z.infer<typeof GraphMemoryUsageDataSchema>;

export const DropGraphsDataSchema = z.object({
  dropped: z.array(GraphStoreCatalogEntrySchema),
});
export type DropGraphsData = z.infer<typeof DropGraphsDataSchema>;

export const StreamRelationshipsDataSchema = z.object({
  graphName: z.string().min(1),
  results: z.array(
    z.object({
      sourceNodeId: z.number().int(),
      targetNodeId: z.number().int(),
      relationshipType: z.string().min(1),
    }),
  ),
});
export type StreamRelationshipsData = z.infer<
  typeof StreamRelationshipsDataSchema
>;

export const StreamNodePropertiesDataSchema = z.object({
  graphName: z.string().min(1),
  results: z.array(
    z.object({
      nodeId: z.number().int(),
      nodeProperty: z.string().min(1),
      propertyValue: z.unknown(),
      nodeLabels: z.array(z.string()).default([]),
    }),
  ),
});
export type StreamNodePropertiesData = z.infer<
  typeof StreamNodePropertiesDataSchema
>;

export const StreamRelationshipPropertiesDataSchema = z.object({
  graphName: z.string().min(1),
  results: z.array(
    z.object({
      sourceNodeId: z.number().int(),
      targetNodeId: z.number().int(),
      relationshipType: z.string().min(1),
      relationshipProperty: z.string().min(1),
      propertyValue: z.unknown(),
    }),
  ),
});
export type StreamRelationshipPropertiesData = z.infer<
  typeof StreamRelationshipPropertiesDataSchema
>;

export const GraphStorePutDataSchema = z.object({
  graphName: z.string().min(1),
  nodeCount: z.number().int().nonnegative(),
  relationshipCount: z.number().int().nonnegative(),
});
export type GraphStorePutData = z.infer<typeof GraphStorePutDataSchema>;

/** One algorithm the kernel offers, with the modes it runs in. */
export const AlgorithmListingSchema = z.object({
  name: z.string().min(1),
  modes: z.array(AlgorithmModeSchema),
});
export type AlgorithmListing = z.infer<typeof AlgorithmListingSchema>;

/**
 * What an algorithm run returns: the configuration the algorithm used
 * (defaults filled in, canonical camelCase keys) and its result. A mutate run
 * also names the node property it wrote to the graph.
 */
export const AlgorithmRunDataSchema = z.object({
  algorithm: z.string().min(1),
  mode: AlgorithmModeSchema,
  graphName: z.string().min(1),
  configuration: z.record(z.string(), z.unknown()),
  result: z.unknown(),
  mutateProperty: z.string().optional(),
});
export type AlgorithmRunData = z.infer<typeof AlgorithmRunDataSchema>;

// Reuse the canonical schema defined in `schema/program.ts`.

function baseForm(session: AbsoluteFormSession) {
  return {
    kind: 'ApplicationForm' as const,
    user: session.user,
    databaseId: session.databaseId,
  };
}

export function createAbsoluteFormClient(
  port: KernelPort,
  session: AbsoluteFormSession,
) {
  const base = baseForm(session);

  async function call(call: ApplicationCall): Promise<unknown> {
    return await invokeApplicationCall(port, call);
  }

  return {
    /** Raw escape hatch (sometimes useful while the protocol is evolving). */
    call,

    graphStoreCatalog: {
      graphExists: async (graphName: string): Promise<GraphExistsData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'graphExists',
          graphName,
        } as any);
        return GraphExistsDataSchema.parse(data);
      },

      listGraphs: async (opts?: {
        graphName?: string;
        includeDegreeDistribution?: boolean;
      }): Promise<ListGraphsData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'listGraphs',
          graphName: opts?.graphName,
          includeDegreeDistribution: opts?.includeDegreeDistribution,
        } as any);
        return ListGraphsDataSchema.parse(data);
      },

      graphMemoryUsage: async (
        graphName: string,
      ): Promise<GraphMemoryUsageData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'graphMemoryUsage',
          graphName,
        } as any);
        return GraphMemoryUsageDataSchema.parse(data);
      },

      dropGraph: async (
        graphName: string,
        opts?: { failIfMissing?: boolean },
      ): Promise<DropGraphsData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'dropGraph',
          graphName,
          failIfMissing: opts?.failIfMissing ?? false,
        } as any);
        return DropGraphsDataSchema.parse(data);
      },

      dropGraphs: async (
        graphNames: string[],
        opts?: { failIfMissing?: boolean },
      ): Promise<DropGraphsData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'dropGraphs',
          graphNames,
          failIfMissing: opts?.failIfMissing ?? false,
        } as any);
        return DropGraphsDataSchema.parse(data);
      },

      streamRelationships: async (
        graphName: string,
        opts?: { relationshipTypes?: string[] },
      ): Promise<StreamRelationshipsData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'streamRelationships',
          graphName,
          relationshipTypes: opts?.relationshipTypes ?? [],
        } as any);
        return StreamRelationshipsDataSchema.parse(data);
      },

      streamNodeProperties: async (
        graphName: string,
        opts?: {
          nodeProperties?: string[];
          nodeLabels?: string[];
          listNodeLabels?: boolean;
        },
      ): Promise<StreamNodePropertiesData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'streamNodeProperties',
          graphName,
          nodeProperties: opts?.nodeProperties ?? [],
          nodeLabels: opts?.nodeLabels ?? [],
          listNodeLabels: opts?.listNodeLabels ?? false,
        } as any);
        return StreamNodePropertiesDataSchema.parse(data);
      },

      streamRelationshipProperties: async (
        graphName: string,
        opts?: {
          relationshipProperties?: string[];
          relationshipTypes?: string[];
        },
      ): Promise<StreamRelationshipPropertiesData> => {
        const data = await call({
          ...base,
          facade: 'graph_store_catalog',
          op: 'streamRelationshipProperties',
          graphName,
          relationshipProperties: opts?.relationshipProperties ?? [],
          relationshipTypes: opts?.relationshipTypes ?? [],
        } as any);
        return StreamRelationshipPropertiesDataSchema.parse(data);
      },
    },

    algorithms: {
      /** Every algorithm the kernel offers, with its modes. */
      list: async (): Promise<AlgorithmListing[]> => {
        const data = await call({ ...base, facade: 'algorithms', op: 'list' });
        return z.array(AlgorithmListingSchema).parse(data);
      },

      /**
       * Run one algorithm on a graph in the catalog. `config` holds the
       * algorithm's settings (and `mutateProperty` for mutate); the kernel
       * refuses keys the algorithm does not declare.
       */
      run: async (args: {
        algorithm: string;
        mode: AlgorithmMode;
        graphName: string;
        config?: Record<string, unknown>;
      }): Promise<AlgorithmRunData> => {
        const data = await call({
          ...base,
          facade: 'algorithms',
          op: args.algorithm,
          mode: args.mode,
          graphName: args.graphName,
          config: args.config ?? {},
        });
        return AlgorithmRunDataSchema.parse(data);
      },
    },

    graphStore: {
      put: async (
        graphName: string,
        snapshot: unknown,
      ): Promise<GraphStorePutData> => {
        const data = await call({
          ...base,
          facade: 'graph_store',
          op: 'put',
          graphName,
          snapshot,
        } as any);
        return GraphStorePutDataSchema.parse(data);
      },
    },

    formEval: {
      evaluate: async (args: {
        graphName: string;
        outputGraphName?: string;
        program: unknown;
        artifacts?: Record<string, unknown>;
      }): Promise<GdsFormEvalEvaluateData> => {
        const data = await call({
          ...base,
          facade: 'form_eval',
          op: 'evaluate',
          graphName: args.graphName,
          outputGraphName: args.outputGraphName,
          program: args.program,
          artifacts: args.artifacts ?? {},
        } as any);
        return GdsFormEvalEvaluateDataSchema.parse(data);
      },
    },
  };
}
