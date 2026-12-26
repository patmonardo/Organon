// A withdrawal tests direct dependence on a cited claim. Shared references
// establish neither entailment nor the truth of an empirical application.
type Span = { file: string; start: number; end: number };
type Entry = { id: string; range: Span; claims: { id: string; evidence: Span[] }[] };
type Relation = { id: string; from: string[]; to: string[] };

export function inspectInference(entry: Entry, relations: Relation[], lines: string[], without?: string) {
  const { file, start, end } = entry.range;
  if (without !== undefined && !entry.claims.some(c => c.id === without)) throw new RangeError('Unknown claim for this entry.');
  const retained = entry.claims.filter(c => c.id !== without);
  const affected = without === undefined ? [] : relations.filter(r => r.from.includes(without) || r.to.includes(without));
  const covered = new Set<number>();
  for (const claim of retained) for (const span of claim.evidence) {
    if (file !== span.file) continue;
    for (let i = Math.max(span.start, start); i <= Math.min(span.end, end); i++) covered.add(i);
  }
  const uncited: Span[] = [];
  for (let i = start; i <= end; i++) {
    if (covered.has(i) || !lines[i - 1].trim()) continue;
    const first = i;
    while (i < end && !covered.has(i + 1)) i++;
    let last = i;
    while (last > first && !lines[last - 1].trim()) last--;
    uncited.push({ file, start: first, end: last });
  }
  return { entry: entry.id, retained: retained.map(c => c.id), affected: affected.map(r => r.id), uncited,
    warrant: 'unestablished' as const };
}
