import type { Branch } from './dhatu';

// Source navigation for the Workbook's one-production-per-line notation.
// NLTK supplies the tree and feature values. Avoid guessing between alternatives.
export function ruleFor(grammar: string, words: string[], nodes: Branch[], index: number) {
  const node = nodes[index];
  const children: Branch[] = [];
  for (const part of nodes.slice(index + 1)) {
    if (part.depth <= node.depth) break;
    if (part.depth === node.depth + 1) children.push(part);
  }
  const matches = grammar.split('\n').flatMap((line, number) => {
    const [head, rhs] = line.trim().split(/\s*->\s*/);
    if (!rhs || head.split('[')[0] !== node.label) return [];
    const categories = rhs.replace(/\[[^\]]*\]/g, '').split(/\s+/);
    const match = children.length ? categories.length === children.length &&
      categories.every((name, i) => name === children[i].label)
      : [`'${words[node.start]}'`, '"' + words[node.start] + '"'].includes(rhs);
    return match ? [{ number, children }] : [];
  });
  return matches.length === 1 ? matches[0] : undefined;
}

export const categories: Record<string, string> = {
  S: 'Sentence', RELCL: 'Relative clause', QUALITY: 'Quality', RESCUE: 'Rescue',
  HOMAGE: 'Homage', ANNOUNCE: 'Announcement', REL: 'Relative pronoun', ADV: 'Adverb',
  ADJ: 'Adjective', SOURCE: 'Source', N: 'Noun', V: 'Verb', CORR: 'Correlative pronoun',
  ABS: 'Absolutive', TEACHER: 'Teacher', WORK: 'Work', TITLE: 'Title',
};

export const notes: Record<string, string> = {
  S: 'The relative clause describes the rescuer. The homage refers back to him. The speaker then announces the treatise. The same x appears in RaisedFrom and BowedTo.',
  RELCL: 'The pronoun yaḥ introduces the person. The quality and the rescue both describe that person. The clause still awaits the homage and the announcement.',
  QUALITY: 'The adverb adds “in every way” to the adjective. The semantics keeps the manner and the extent of overcoming darkness distinct.',
  RESCUE: 'The verb takes the world as its object and the mire as its source. The relative clause supplies the person who raised the world.',
  HOMAGE: 'The two datives tasmai and yathārtha-śāstre point to the recipient. The speaker bows to that teacher.',
  ANNOUNCE: 'The work and its title agree. The future verb puts the exposition ahead of the speaker.',
  REL: 'The nominative marks the one who raised the world. The semantic expression introduces x and applies three descriptions to that same x.',
  CORR: 'The dative marks the recipient of the bow. This token contributes agreement features. The homage rule combines the meanings of the bow and the teacher.',
};
export const featureNames: Record<string, string> = {
  CASE: 'Case', GEN: 'Gender', NUM: 'Number', TENSE: 'Tense', PERS: 'Person',
};
export const values: Record<string, string> = {
  sg: 'singular', pl: 'plural', m: 'masculine', n: 'neuter', f: 'feminine',
  nom: 'nominative', dat: 'dative', abl: 'ablative', acc: 'accusative',
};
