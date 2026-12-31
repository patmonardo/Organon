import { z } from 'zod';

const name = z.string().trim().min(1);

export const DivisionSchema = z.object({
  genus: name,
  respect: name,
  members: z.tuple([name, name]),
});

export const ObservationSchema = z.object({
  id: name,
  marks: z.record(z.string(), z.boolean().nullable()),
});

export type Division = z.infer<typeof DivisionSchema>;
export type Observation = z.infer<typeof ObservationSchema>;

/**
 * Organon's reading of the disjunctive judgment (judgm-nec-c-001).
 * In one respect each member must be the remainder of the genus when
 * the other is removed. Test the genus independently of their union.
 * The caller supplies the respect. Its necessity remains open.
 */
export function reflectDivision(division: Division, observations: readonly Observation[]) {
  const { genus, respect, members } = DivisionSchema.parse(division);
  const [left, right] = members;
  const seen = new Set<string>();
  const afterLeft: string[] = [];
  const afterRight: string[] = [];
  const leftOnly: string[] = [];
  const rightOnly: string[] = [];
  const overlap: string[] = [];
  const uncovered: string[] = [];
  const outside: string[] = [];
  const unknown: string[] = [];

  for (const observation of observations) {
    const { id, marks } = ObservationSchema.parse(observation);
    if (seen.has(id)) throw new Error(`Duplicate observation: ${id}`);
    seen.add(id);
    const mark = (key: string) => Object.hasOwn(marks, key) ? marks[key] : null;
    const g = mark(genus);
    const a = mark(left);
    const b = mark(right);

    // What the other member would have to cover, even if its mark is missing.
    if (g && a === false) afterLeft.push(id);
    if (g && b === false) afterRight.push(id);

    // A known violation survives even when another mark is unavailable.
    if (a && b) overlap.push(id);
    if (g === false && (a || b)) outside.push(id);
    if (g && a === false && b === false) uncovered.push(id);
    if (g && a && b === false) leftOnly.push(id);
    if (g && b && a === false) rightOnly.push(id);
    if (g == null || a == null || b == null) unknown.push(id);
  }

  const coincident = left === right;
  const refuted = coincident || overlap.length + uncovered.length + outside.length > 0;
  const incomplete = unknown.length > 0 || !leftOnly.length || !rightOnly.length;
  const status = refuted ? 'refuted' : incomplete ? 'open' : 'fits-sample';
  return {
    genus, respect, members, status,
    remainders: { afterLeft, afterRight },
    witnesses: { leftOnly, rightOnly },
    objections: { coincident, overlap, uncovered, outside },
    unknown,
  } as const;
}
