import { z } from 'zod';
import * as BF from '../sdsl/baseframe';
import * as MF from '../sdsl/metaframe';
import type { AgentApi } from '../sdsl/agent.generated';
import type { CollectionScope } from '@organon/logic';

const identity = { id: 'directory', name: 'Directory' } as const;

type Directory = { nodes: readonly { id: string; key: string; label: string }[] };
type Frames = Pick<AgentApi['collections'], 'baseframe' | 'metaframe'>;
const entry = z.object({ path: z.string(), kind: z.string() });

const lookup = z.strictObject({ key: z.string().trim().min(1).max(160), label: z.string().trim().min(1).max(64) });

// The host supplies the declarations. A running instance retains the Directory,
// never a caller's credentials, Monitor, results or Kernel connection.
export function applicationDirectory<D extends Directory>(read: () => D) {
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
