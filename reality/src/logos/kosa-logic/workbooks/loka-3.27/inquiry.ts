// Shared by the command-line exercise and Studio. All turns stay local.
import { RootAgent } from '../../../../../../agent/src/agent/RootAgent';
import type { readProjection } from './projection';

type Projection = ReturnType<typeof readProjection>;
export type Task = 'attribute' | 'explore';
export const pair = (from: string, to: string) => from + ' → ' + to;

export function inquiry({ topic, judgment }: Projection) {
  const { nodes, edges, metadata } = topic.graph;
  const labels = new Map(nodes.map(node => [node.id, node.label]));
  const pairs = (relation: string) => edges.filter(e => e.relation === relation)
    .map(e => [labels.get(e.source)!, labels.get(e.target)!] as const);
  const members = pairs('KindOf');
  const allowed = pairs('AllowsTransition');
  const named = pairs('MemberTransition').map(([a, b]) => pair(a, b));
  const candidates = members.flatMap(([a, from]) => members
    .filter(([, to]) => allowed.some(([x, y]) => x === from && y === to))
    .map(([b]) => pair(a, b)));
  if (new Set(members.map(([a]) => a)).size !== members.length || !named.every(p => candidates.includes(p))) {
    throw new Error('The selected examples disagree with their kinds');
  }
  return { id: topic.identity.id, source: metadata.source, members, candidates, named, judgment };
}
export type Inquiry = ReturnType<typeof inquiry>;

export function examine(study: Inquiry, from: string, to: string) {
  const kinds = new Map(study.members);
  if (!kinds.has(from) || !kinds.has(to)) throw new Error('Choose members of this study');
  const selected = pair(from, to);
  return {
    selected, kinds: pair(kinds.get(from)!, kinds.get(to)!),
    allowed: study.candidates.includes(selected), named: study.named.includes(selected),
  };
}

// The Task sets the scope of the judgment. The reviewer supplies the rationale.
// Only the two methods of this study are executable.
export async function reviewMethod(study: Inquiry, task: Task, from: string, to: string, reason?: string) {
  const test = examine(study, from, to);
  const attribute = task === 'attribute';
  const goal = {
    id: study.id, type: 'editorial',
    description: attribute ? 'Recover the selected examples' : 'Explore candidates permitted by the rule',
  };
  const agent = new RootAgent({
    intent: { kind: 'taw.intent', payload: { goal } },
    context: {
      id: 'draft', timestamp: new Date().toISOString(), goal, facts: [],
      schema: { id: 'examples', fieldCount: 0, requiredFields: [], optionalFields: [] },
    },
  });
  function run(action: string, output: string[]) {
    return {
      act: { kind: 'taw.act' as const, payload: { goalId: goal.id, action } },
      result: { kind: 'taw.result' as const, payload: { goalId: goal.id, ok: true, output } },
    };
  }
  const { judgment } = study;
  const { view, turn: first } = await agent.step(() => run('AllowsTransition', study.candidates), {
    review: ({ result }) => {
      const output = result.payload.output;
      if (!Array.isArray(output)) throw new Error('Expected a list of candidates');
      const extra = output.filter(p => !study.named.includes(p));
      return {
        id: study.id + '.method-review',
        reviewerId: reason === undefined ? 'example-editor' : 'local-reader',
        modelRef: study.source,
        statement: attribute ? judgment.statement : 'Keep the permitted pairs as candidates for investigation.',
        rationale: reason ?? (attribute ? judgment.rationale : 'The task asks which kinds fit. Requiring a named example would discard candidates.'),
        affected: judgment.affected,
        consequence: attribute ? judgment.consequence : 'Inferring impossibility from silence would close open questions.',
        proposedMethod: attribute ? judgment.proposedMethod : 'AllowsTransition',
        evidence: [{
          id: 'excess-pairs', kind: 'observation', dataRef: study.source + '#relations',
          description: extra.length + ' additional pairs beyond the selected examples.',
          metadata: test,
        }],
      };
    },
  });
  if (!view) throw new Error('The Agent could not review this result');
  const { turn: second } = await agent.step(({ state }) => {
    const method = state.lastView?.claim.context.proposedMethod;
    if (method === 'MemberTransition') return run(method, study.named);
    if (method === 'AllowsTransition') return run(method, study.candidates);
    throw new Error('Unknown review method');
  });
  return { goal, test, first: first.result!.payload, view, method: second.act!.payload.action, second: second.result!.payload };
}
