import { z } from 'zod';
import type { CollectionScope } from '@organon/logic';
import type { AgentApi } from '../../src/sdsl/agent.generated';
import * as DF from '../../src/sdsl/dataframe';
import { logic_frame } from '../../src/sdsl/logicframe';
import { edge, graph_frame } from '../../src/sdsl/graphframe';
import type { directoryFromApplications } from './entries';
import { keyLimit } from './index';

const row = z.object({
  path: z.string(), key: z.string(), kind: z.string(), name: z.string(), parent: z.string().nullable(),
});

export async function collectDirectory(
  frames: AgentApi['collections'], scope: CollectionScope, { nodes }: ReturnType<typeof directoryFromApplications>,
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
  if (ids.size !== nodes.length || rows.length !== nodes.length || nodes.some(n => !ids.has(n.id))) {
    throw new Error('Directory paths changed during collection.');
  }
  const edges = rows.flatMap(({ parent }, i) => {
    if (parent === null) return [];
    const owner = ids.get(parent);
    if (owner === undefined) throw new Error('Missing owner ' + parent);
    return [edge(owner, i, 'CONTAINS')];
  });
  const graph = graph_frame([...ids.values()], edges).stream_relationships(['CONTAINS']);
  const keys = logic_frame(rows.map(r => r.key), keyLimit).evaluate(['exists x.Long(x)']);
  const documents = rows.map(r => r.name);
  const [topology, limits, corpus] = await Promise.all([
    frames.graphframe.collect({ ...scope, program: graph }),
    frames.logicframe.collect({ ...scope, program: keys }),
    frames.logicframe.corpus.wordIndex({ ...scope, program: { documents } }),
  ]);
  if (!topology.ok) throw topology.error;
  if (!limits.ok) throw limits.error;
  if (!corpus.ok) throw corpus.error;

  const owners = new Map(topology.output.rows.map(link => [link.targetNodeId, rows[link.sourceNodeId].path]));
  const { terms, positions } = corpus.output;
  return {
    source: data.source, profile: data.output.columns, graph: topology.output,
    limit: limits.output, terms,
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
