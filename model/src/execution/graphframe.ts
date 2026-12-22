import { GdsCollectionsOperations } from '@organon/logic';
import type { Program, Result } from '../sdsl/graphframe';
import { directCollect } from './direct-collect';

function verify({ snapshot, relationshipTypes }: Program, { nodeCount, rows }: Result) {
  // Streaming can regroup edges. Preserve direction, original IDs and multiplicity.
  const types = new Set(relationshipTypes);
  const remaining = new Map<string, number>();
  for (const { source, target, type } of snapshot.relationships) {
    if (types.size && !types.has('*') && !types.has(type)) continue;
    const key = JSON.stringify([source, target, type]);
    remaining.set(key, (remaining.get(key) ?? 0) + 1);
  }
  for (const { sourceNodeId, targetNodeId, relationshipType } of rows) {
    const key = JSON.stringify([sourceNodeId, targetNodeId, relationshipType]);
    const count = remaining.get(key);
    if (!count) throw new Error('Unexpected GraphFrame relationship');
    if (count === 1) remaining.delete(key);
    else remaining.set(key, count - 1);
  }
  if (remaining.size || nodeCount !== snapshot.nodes.length) throw new Error('Incomplete GraphFrame topology');
}

export const collect = directCollect(GdsCollectionsOperations.graphframe, verify);
