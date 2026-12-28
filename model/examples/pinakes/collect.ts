import { z } from 'zod';
import type { CollectionScope } from '@organon/logic';
import type { AgentApi } from '../../src/sdsl/agent.generated';
import * as DF from '../../src/sdsl/dataframe';
import { edge, graph_frame } from '../../src/sdsl/graphframe';
import { DirectoryKind, type DirectoryNode } from './schema';

const row = z.object({
  path: z.string(), key: z.string(), kind: DirectoryKind, name: z.string(), parent: z.string().nullable(),
});

export async function collectDirectory(
  frames: AgentApi['collections'], scope: CollectionScope, { nodes }: { nodes: DirectoryNode[] },
) {
  // Keep the exact paths as identities. Ordinals exist only inside this collection.
  const table = DF.tbl_def({
    path: DF.str(nodes.map(n => n.id)), key: DF.str(nodes.map(n => n.key)),
    kind: DF.str(nodes.map(n => n.label)), name: DF.str(nodes.map(n => n.name)),
    parent: DF.str(nodes.map(n => n.parent)),
  });
  const data = await frames.dataframe.collect({ ...scope, program: table });
  if (!data.ok) throw data.error;
  const rows = data.output.rows.map(r => row.parse(r));
  const ids = new Map(rows.map((r, i) => [r.path, i]));
  if (ids.size !== nodes.length || rows.length !== nodes.length || nodes.some(n => {
    const i = ids.get(n.id);
    if (i === undefined) return true;
    const r = rows[i];
    return n.key !== r.key || n.label !== r.kind || n.name !== r.name || n.parent !== r.parent;
  })) throw new Error('Directory entries changed during collection.');
  const edges = rows.flatMap(({ parent }, i) => {
    if (parent === null) return [];
    const owner = ids.get(parent);
    if (owner === undefined) throw new Error('Missing owner ' + parent);
    return [edge(owner, i, 'CONTAINS')];
  });
  const graph = graph_frame([...ids.values()], edges).stream_relationships(['CONTAINS']);
  const documents = rows.map(r => r.name);
  const [topology, corpus] = await Promise.all([
    frames.graphframe.collect({ ...scope, program: graph }),
    frames.logicframe.corpus.wordIndex({ ...scope, program: { documents } }),
  ]);
  if (!topology.ok) throw topology.error;
  if (!corpus.ok) throw corpus.error;

  const owners = new Map(topology.output.rows.map(link => [link.targetNodeId, rows[link.sourceNodeId].path]));
  if (owners.size !== edges.length || rows.some((r, i) => (owners.get(i) ?? null) !== r.parent)) {
    throw new Error('Directory ownership changed during collection.');
  }
  const { terms, positions } = corpus.output;
  return {
    source: data.source, profile: data.output.columns, graph: topology.output,
    terms,
    entries: rows.map((r, i) => ({
      ...r, owner: owners.get(i), positions: positions[i],
    })),
  };
}

export type Collection = Awaited<ReturnType<typeof collectDirectory>>;

// Positions are UTF-8 byte offsets in the original name, including repeated words.
export function occurrences(entry: Collection['entries'][number], term: number) {
  const ranges = [];
  const bytes = new TextEncoder().encode(entry.name);
  const decoder = new TextDecoder();
  const { positions } = entry;
  for (let i = 0; i < positions.length; i += 3) {
    if (positions[i] !== term) continue;
    const start = positions[i + 1], end = positions[i + 2];
    ranges.push({ start, end, text: decoder.decode(bytes.subarray(start, end)) });
  }
  return ranges;
}
