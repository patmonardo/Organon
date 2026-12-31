// Run from the repository root with pnpm --filter @organon/agent exec tsx examples/hol-reflection.ts
import { execFileSync } from 'node:child_process';
import { z } from 'zod';
import { RootAgent } from '../src/agent/RootAgent';
import { DivisionSchema, ObservationSchema } from '../src/reflection/division';
import { reviewDivision, type CaseStudy } from '../src/reflection/review-division';

function run(example: string): unknown {
  const stdout = execFileSync('cargo', [
    'run', '--quiet', '--locked', '-p', 'gds', '--example', example, '--', '--json',
  ], { cwd: new URL('../../', import.meta.url), encoding: 'utf8' });
  return JSON.parse(stdout);
}

function study(): CaseStudy {
  const reading = DivisionSchema.omit({ respect: true }).extend({
    hypotheses: z.number().int().positive(),
  });
  const proofs = z.tuple([reading, reading]).parse(run('hol_subjectivity'));
  const [original, repeated] = proofs;
  const [left, right] = original.members;
  if (left === right || original.genus !== repeated.genus || repeated.members.some(m => m !== left)) {
    throw new Error('Expected the same inference with its first predicate repeated');
  }
  return {
    genus: original.genus,
    respect: 'grammatical use of each token',
    observationRef: 'gds/examples/dataset_mf_marks.rs',
    observations: z.array(ObservationSchema).parse(run('dataset_mf_marks')),
    derivations: proofs.map(({ members, genus, hypotheses }) => ({
      members,
      dataRef: 'gds/examples/hol_subjectivity.rs',
      description: `HOL inferred ${genus} from ${members.join(' or ')} under ${hypotheses} hypotheses.`,
    })),
  };
}

const goal = { id: 'division', type: 'review', description: 'Does reasoning by cases warrant the division?' };
const agent = new RootAgent({
  intent: { kind: 'taw.intent', payload: { goal } },
  context: {
    id: 'rose', timestamp: new Date().toISOString(), goal, facts: [],
    schema: { id: 'readings', fieldCount: 0, requiredFields: [], optionalFields: [] },
  },
});
const step = { goalId: goal.id, stepId: 'repeat-predicate' };
const { view } = await agent.step(() => ({
  act: { kind: 'taw.act', payload: { ...step, action: 'Repeat the first predicate and replay the inference' } },
  result: { kind: 'taw.result', payload: { ...step, ok: true, output: study() } },
}), { review: reviewDivision('rose.division', 'reflection') });

if (!view) throw new Error('Missing Agent review');
for (const evidence of view.provenance.evidence) {
  if (evidence.kind === 'derivation') console.log(evidence.description);
}
console.log(view.claim.statement);
console.log(view.justification.rationale);
console.log(view.claim.context.proposedMethod);
