import { Component, Idea, type Program, type Result } from '@sdk/sdsl/logicframe';

export const components = Object.values(Idea.logic);
export type ComponentName = Component['name'];
export const titles = { corpus: 'Corpus', language: 'Language', logic: 'Logic' } as const;
export const saved = {
  corpus: 'Sources and documents identify the texts. Annotations locate spans in them, with layer definitions and tagsets.',
  language: 'Language modules record their selection, ports, sorts, declarations and constraints. Counts and lexicon entries belong to a module.',
  logic: 'Logic records admitted and refused modules, their ordering, formulas, proofs and the assumptions used by each proof.',
} satisfies Record<ComponentName, string>;

export function componentEntries(entries: readonly unknown[]) {
  return entries.flatMap(row => {
    const entry = Component.safeParse(row);
    return entry.success ? [entry.data] : [];
  });
}

export function componentHref(name: ComponentName) {
  return '/logicframe?component=' + name;
}

export function componentSummary(program: Program, result?: Result) {
  const { documents, threshold, formulas } = program;
  return {
    corpus: documents.length + (documents.length === 1 ? ' document' : ' documents'),
    language: 'Long(x) · > ' + threshold,
    logic: result ? result.claims.filter(c => c.truth).length + ' of ' + formulas.length + ' true'
      : formulas.length + (formulas.length === 1 ? ' claim' : ' claims'),
  };
}

export function evidence(formula: Program['formulas'][number], rows: Result['rows']) {
  const universal = formula === 'all x.Long(x)';
  const example = rows.find(row => row.long !== universal);
  if (!example) return universal ? 'Every document satisfies Long(x).' : 'No document satisfies Long(x).';
  return (universal ? 'Counterexample' : 'Witness') + ' · ' + example.id + ' · ' + example.length + (example.length === 1 ? ' character' : ' characters');
}
