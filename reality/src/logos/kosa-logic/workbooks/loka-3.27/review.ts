// Local replay of a proposed editorial review. No external actions or approvals.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { RootAgent } from '../../../../../../agent/src/agent/RootAgent';
import { folder, topic } from './projection';

const idea = readFileSync(new URL('IDEA.md', import.meta.url), 'utf8');
const review = idea.split('## Review of the Method')[1]?.split('## ')[0];
assert(review, 'Missing editorial review');
const judgment = Object.fromEntries(
  [...review.matchAll(/^\| (\w+) \| ([^|\n]+) \|$/gm)]
    .filter(([, key]) => key !== 'Field')
    .map(([, key, value]) => [key, value]),
);

const { nodes, edges } = topic.graph;
const labels = new Map(nodes.map(node => [node.id, node.label]));
const pairs = (relation: string) => edges
  .filter(edge => edge.relation === relation)
  .map(edge => [labels.get(edge.source)!, labels.get(edge.target)!] as const);
const kinds = pairs('KindOf');
const allowed = pairs('AllowsTransition');
const named = pairs('MemberTransition');
const pair = (a: string, b: string) => a + ' → ' + b;
const examples = named.map(([a, b]) => pair(a, b));
const join = kinds.flatMap(([a, from]) => kinds
  .filter(([, to]) => allowed.some(([x, y]) => x === from && y === to))
  .map(([b]) => pair(a, b)));

const goal = { id: topic.identity.id, type: 'editorial', description: 'Recover the selected examples' };
const agent = new RootAgent({
  intent: { kind: 'taw.intent', payload: { goal } },
  context: {
    id: 'draft', timestamp: new Date().toISOString(), goal, facts: [],
    schema: { id: 'examples', fieldCount: 0, requiredFields: [], optionalFields: [] },
  },
});

function run(action: string, output: string[]) {
  const goalId = goal.id;
  return {
    act: { kind: 'taw.act' as const, payload: { goalId, action } },
    result: { kind: 'taw.result' as const, payload: { goalId, ok: true, output } },
  };
}

async function exercise() {
  const { view } = await agent.step(() => run('AllowsTransition', join), {
    review: ({ result }) => {
      const output = result.payload.output;
      assert(Array.isArray(output));
      const extra = output.filter(p => !examples.includes(p));
      assert(extra.includes('craving → formations'));
      return {
        id: 'vak-3.27.method-review',
        reviewerId: 'example-editor',
        modelRef: topic.graph.metadata.source,
        statement: judgment.statement,
        rationale: judgment.rationale,
        affected: judgment.affected,
        consequence: judgment.consequence,
        proposedMethod: judgment.proposedMethod,
        evidence: [{
          id: 'excess-pairs',
          kind: 'observation',
          dataRef: folder + '/CONCEPT.md#relations',
          description: extra.length + ' additional pairs, including craving → formations.',
        }],
      };
    },
  });

  // The Workflow chooses a local comparison. No method from free text is executed.
  const { turn } = await agent.step(({ state }) => {
    const proposal = state.lastView?.claim.context.proposedMethod;
    assert.equal(proposal, 'MemberTransition');
    assert(examples.every(p => join.includes(p)));
    return run(proposal, examples);
  });
  assert.deepEqual(turn.result?.payload.output, examples);
  assert(examples.includes('ignorance → formations'));
  assert(!examples.includes('craving → formations'));
  console.log({ candidates: join.length, named: examples.length, judgment: view?.claim });
}

exercise().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
