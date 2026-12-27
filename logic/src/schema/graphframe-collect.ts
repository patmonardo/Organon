import { collectionOperation } from './collection-operation';
import { z } from 'zod';
import { GraphSnapshotSchema } from './graphframe';

// DirectCollect uses a request-local topology, with the same IDs and types as
// graphPut and streamRelationships. There is no catalog name or mutation.
const nodeId = GraphSnapshotSchema.shape.nodes.element.nonnegative();
const relationshipType = z.string().trim().min(1).max(64);
export const Edge = z.strictObject({ source: nodeId, target: nodeId, type: relationshipType });
export const Program = z.strictObject({
  snapshot: z.strictObject({
    nodes: z.array(nodeId).min(1).max(256),
    relationships: z.array(Edge).max(2048),
  }),
  relationshipTypes: z.array(relationshipType).max(64),
}).superRefine(({ snapshot: { nodes, relationships } }, ctx) => {
  const ids = new Set(nodes);
  if (ids.size !== nodes.length) ctx.addIssue({ code: 'custom', message: 'Node IDs must be unique' });
  for (const { source, target } of relationships) {
    if (!ids.has(source) || !ids.has(target)) {
      ctx.addIssue({ code: 'custom', message: 'Unknown endpoint in edge ' + source + ' → ' + target });
      break;
    }
  }
});
export type Program = z.infer<typeof Program>;
export const Result = z.strictObject({
  nodeCount: z.int().nonnegative(),
  rows: z.array(z.strictObject({
    sourceNodeId: nodeId, targetNodeId: nodeId, relationshipType,
  })),
});
export type Result = z.infer<typeof Result>;

export const Collect = collectionOperation('graphframe.collect', Program, Result);
