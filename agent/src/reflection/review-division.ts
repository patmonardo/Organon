import { z } from 'zod';
import type { AgentReviewer } from '../agent/review';
import { DivisionSchema, ObservationSchema, reflectDivision } from './division';

const text = z.string().trim().min(1);

// The host supplies successful conditional derivations and independently
// observed marks. All readings concern the same genus in the same respect.
export const CaseStudySchema = z.object({
  genus: DivisionSchema.shape.genus,
  respect: DivisionSchema.shape.respect,
  observationRef: text,
  observations: z.array(ObservationSchema),
  derivations: z.array(z.object({
    members: DivisionSchema.shape.members,
    dataRef: text,
    description: text,
  })).min(1),
});

export type CaseStudy = z.infer<typeof CaseStudySchema>;

function explain(report: ReturnType<typeof reflectDivision>) {
  const { members, witnesses, objections, unknown } = report;
  const reasons: string[] = [];
  if (objections.coincident) reasons.push('one predicate occupies both places');
  if (objections.overlap.length) reasons.push(`both hold at ${objections.overlap.join(', ')}`);
  if (objections.uncovered.length) reasons.push(`neither covers ${objections.uncovered.join(', ')}`);
  if (objections.outside.length) reasons.push(`a member exceeds the genus at ${objections.outside.join(', ')}`);
  if (unknown.length) reasons.push(`marks are missing at ${unknown.join(', ')}`);
  if (report.status === 'open' && !unknown.length) reasons.push('each side needs a witness');
  if (report.status === 'fits-sample') {
    reasons.push(`the sample distinguishes ${witnesses.leftOnly.join(', ')} from ${witnesses.rightOnly.join(', ')}`);
  }
  const judgment = `For ${members.join(' or ')}, ${new Intl.ListFormat('en').format(reasons)}.`;
  if (!objections.uncovered.length) return judgment;
  const required = report.remainders.afterLeft.join(', ');
  return `${judgment} Removing ${members[0]} from the observed ${report.genus} occurrences leaves ${required} for the other member to cover.`;
}

/** Review the method of taking a successful inference by cases as warrant for its division. */
export function reviewDivision(id: string, reviewerId: string): AgentReviewer {
  return ({ result }) => {
    if (!result.payload.ok) throw new Error('Division review requires completed derivations');
    const study = CaseStudySchema.parse(result.payload.output);
    const { genus, respect, observations, derivations } = study;
    const reports = derivations.map(({ members }) =>
      reflectDivision({ genus, respect, members }, observations),
    );
    const counterexample = reports.some(r => r.status === 'refuted');
    return {
      id, reviewerId,
      modelRef: 'A successful inference by cases warrants its division.',
      statement: counterexample
        ? `A valid inference survives a defective division of ${genus}.`
        : `The ground for dividing ${genus} remains open.`,
      rationale: [`Consider ${genus} under ${respect}.`, ...reports.map(explain)].join(' '),
      evidence: [
        ...derivations.map(({ dataRef, description }, i) => ({
          id: `${id}.case.${i}`, kind: 'derivation' as const, dataRef, description,
          metadata: { report: reports[i] },
        })),
        {
          id: `${id}.marks`, kind: 'observation', dataRef: study.observationRef,
          description: `Membership under ${respect}.`, metadata: { observations },
        },
        {
          id: `${id}.source`, kind: 'citation',
          dataRef: 'reality/src/logos/hegel-logic/concept/subject/judgment/necessity.txt#L279-L318',
          description: 'Disjunctive judgment requires a principle connecting and distinguishing the species.',
        },
      ],
      affected: 'Anyone using the proposed alternatives to classify an occurrence.',
      consequence: 'An unexamined division can count an occurrence twice or leave it out.',
      proposedMethod: 'Retain the conditional inference. Check each member against the remainder of the genus after excluding the other. Justify the respect of division separately.',
    };
  };
}
