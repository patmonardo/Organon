import { initialScript, parseScript, type Program } from '../../src/sdsl/graphframe';

// The shared example includes both edge types. A supplied GF program keeps
// its own selection, isolated nodes, original IDs and parallel edges.
export const exampleGraph: Program = { ...parseScript(initialScript), relationshipTypes: [] };

export function selectedGraph({ snapshot, relationshipTypes }: Program) {
  const types = new Set(relationshipTypes);
  if (!types.size || types.has('*')) return snapshot;
  return { nodes: snapshot.nodes, relationships: snapshot.relationships.filter(e => types.has(e.type)) };
}
