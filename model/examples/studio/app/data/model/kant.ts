import type { KantCorpus } from '../../../../../../reality/src/logos/kant-logic/workbooks';

// Studio's reading guide groups the tables by title. These links are distinct
// from the relations the Workbook authors recorded between particular claims.
const titles = [
  {
    name: 'Quantity', judgment: 'Universal, particular, singular', categories: 'Unity, plurality, totality',
    schema: 'Number through successive addition', principle: 'Axioms of Intuition', part: 'i',
  },
  {
    name: 'Quality', judgment: 'Affirmative, negative, infinite', categories: 'Reality, negation, limitation',
    schema: 'Degree to which sensation fills time', principle: 'Anticipations of Perception', part: 'ii',
  },
  {
    name: 'Relation', judgment: 'Categorical, hypothetical, disjunctive', categories: 'Substance, causality, community',
    schema: 'Persistence, succession and simultaneity under rules', principle: 'Analogies of Experience', part: 'iii',
  },
  {
    name: 'Modality', judgment: 'Problematic, assertoric, apodictic', categories: 'Possibility, actuality, necessity',
    schema: 'Some time, a determinate time, all time', principle: 'Postulates of Empirical Thinking', part: 'iv',
  },
];

export function kantStudy({ index, readings, claimCount }: KantCorpus, query: Record<string, string | string[] | undefined>) {
  const root = 'kant-subjpath-fourfold';
  const entry = query.claim !== undefined
    ? readings.find(e => e.claims.some(c => c.id === query.claim))
    : readings.find(e => e.id === (query.entry ?? root));
  if (!entry) return null;
  const origin = readings.find(e => e.id === root);
  const branches = titles.map(({ name, judgment, categories, schema, principle, part }) => {
    const id = 'kant-subjpath-' + name.toLowerCase();
    if (!origin?.relations.some(r => r.type === 'unfolds_to' && r.target === id && r.title)) {
      throw new SyntaxError('Missing Logogenesis branch ' + id);
    }
    return { id, name, categories, steps: [
      { name: 'Judgment', text: judgment, id: 'kant-trans-concepts-table' },
      { name: 'Categories', text: categories, id: 'kant-trans-concepts-categories', claim: 'kant-trans-concepts-categories-c2' },
      { name: 'Schema', text: schema, id: 'kant-trans-principles-time' },
      { name: 'Principle', text: principle, id: 'kant-trans-principles-' + part },
    ] };
  });
  const axis = branches.find(b => b.id === entry.id) ??
    branches.find(b => b.id === query.axis && b.steps.some(s => s.id === entry.id));
  const focus = entry.claims.find(c => c.id === query.claim) ?? entry.claims[0];
  const book = index.find(b => b.file === entry.file)!;
  const incoming = readings.flatMap(e => e.relations
    .filter(r => r.target === entry.id && r.title)
    .map(r => ({ id: e.id, title: e.title, type: r.type })));
  return {
    index, book, entry, focus: focus.id, branches, axis, incoming,
    entryCount: readings.length, claimCount,
  };
}

export type KantStudy = NonNullable<ReturnType<typeof kantStudy>>;
