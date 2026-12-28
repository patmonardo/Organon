import { z } from 'zod';
import { keyLimit } from './schema';
import * as BF from '../../src/sdsl/baseframe';
import * as MF from '../../src/sdsl/metaframe';
import type { AgentApi } from '../../src/sdsl/agent.generated';
import type { CollectionScope } from '@organon/logic';

export const identity = { id: 'pinakes', name: 'Pinakes' } as const;

// Optional declaration for the standalone server’s Directory methods.
export const resolveName = { id: 'resolve', name: 'Resolve a name' } as const;
export const collectNames = { id: 'collect', name: 'Collect Directory' } as const;
export const inspectSchema = { id: 'schema', name: 'Inspect a schema' } as const;
export const application = {
  ...identity, methods: [resolveName, collectNames, inspectSchema],
  requires: [
    '/collections/baseframe/collect', '/collections/metaframe/collect',
    '/collections/dataframe/collect',
    '/collections/logicframe/corpus/wordIndex', '/collections/graphframe/collect',
  ],
} as const;

type Directory = { nodes: { id: string; key: string; label: string }[] };
type Frames = Pick<AgentApi['collections'], 'baseframe' | 'metaframe'>;
const entry = z.object({ path: z.string(), kind: z.string() });

export const lookup = z.strictObject({ key: z.string().trim().min(1).max(keyLimit), label: z.string().trim().min(1).max(64) });

// The host supplies the declarations. A running instance retains the Directory,
// never a caller's credentials, Monitor, results or Kernel connection.
export function pinakes<D extends Directory>(read: () => D) {
  return {
    ...identity,
    activate() {
      const directory = read();
      async function resolve(frames: Frames, scope: CollectionScope, query: z.input<typeof lookup>) {
        // Capture one snapshot for both Frames even if registrations change during collection.
        const { nodes } = directory;
        const graph = BF.knowledge_graph(BF.tbl_def({
          id: BF.str(nodes.map(n => n.id)), label: BF.str(nodes.map(n => n.label)), key: BF.str(nodes.map(n => n.key)),
        }));
        const { key, label } = lookup.parse(query);
        const path = BF.matching(BF.node('n').with_property('key', key));
        const program = BF.gql_return(graph, path,
          BF.gql_col('n', 'id').alias('path'), BF.gql_col('n', 'label').alias('kind'));
        const found = await frames.baseframe.collect({ ...scope, program });
        if (!found.ok) throw found.error;
        const candidates = found.output.table.rows.map(row => entry.parse(row));
        const base = { key, label, candidates, source: found.source, gql: BF.notation(program), size: nodes.length };
        if (!candidates.length) return { ...base, matches: [], selection: null };

        // Resolve only the type the caller requested. Preserve ambiguous results.
        const design = MF.meta_frame(MF.tbl_def({
          path: MF.str(candidates.map(n => n.path)), kind: MF.str(candidates.map(n => n.kind)),
        }), MF.model('directory'), [MF.feature('matches', MF.col('kind').eq(label))],
        MF.plan().select_where('matches').project('path', 'kind'));
        const selected = await frames.metaframe.collect({ ...scope, program: design });
        if (!selected.ok) throw selected.error;
        return { ...base, matches: selected.output.table.rows.map(row => entry.parse(row)),
          selection: { source: selected.source, script: MF.formatScript(design) } };
      }
      return { api: { directory, resolve } };
    },
  };
}
