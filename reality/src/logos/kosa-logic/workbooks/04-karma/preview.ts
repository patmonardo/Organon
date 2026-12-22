// A local projection of the opening Workbook. The numbered studies supply
// the evidence. Do not infer any links from the Cartesian product of terms.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { KnowledgeGraphSchema } from '../../../../../../agent/src/schema/graph';

const root = 'reality/src/logos/kosa-logic';
const workbook = 'OPENING-WORKBOOK.md';
const read = (file: string) => readFileSync(new URL(file, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const terms = new Map([
  ['Differentiation of the world', 'world_differentiation'],
  ['Beings and their receptacle-world', 'both_worlds'],
  ['Karma', 'karma'], ['Cetanā', 'cetana'], ['Action after willing', 'after_willing'],
  ['Mental action', 'mental'], ['Verbal action', 'verbal'], ['Bodily action', 'bodily'],
  ['Basis', 'basis'], ['Intrinsic nature', 'nature'], ['Origination', 'origination'],
  ['Manifestation', 'vijnapti'], ['Non-disclosing continuity', 'avijnapti'],
]);
const nodes = [...terms].map(([label, id]) => ({ id, label, type: 'concept' as const }));
const text = read(workbook);
const blocks = text.split(/(?=^- c\d+\. id: )/m).slice(1);
const edges = blocks.map(block => {
  const lines = block.split('\n\n')[0].split('\n');
  const id = lines[0].split('. id: ')[1];
  assert(/^karma-40[12]-[a-z]+-c\d+$/.test(id), id);
  function field(key: string) {
    const prefix = '  - ' + key + ': ';
    const matches = lines.filter(line => line.startsWith(prefix));
    assert.equal(matches.length, 1, id + ' needs one ' + key);
    const value = matches[0].slice(prefix.length);
    assert(value, id + ' has an empty ' + key);
    return value;
  }
  const source = terms.get(field('subject'));
  const target = terms.get(field('object'));
  assert(source && target, id + ' uses an unknown term');
  const relation = field('predicate');
  const voice = field('voice');
  const modality = field('modality');
  const warrant = field('warrant');
  const citation = /^\[.+?\]\(\.\.\/\.\.\/04-karma\/(VAK_4\.0[12](?:_bhasya)?\.md)#L(\d+)-L(\d+)\)$/.exec(field('evidence'));
  assert(citation, id + ' needs a passage from the opening pair');
  const [, file, start, end] = citation;
  const linesOfStudy = read('../../04-karma/' + file).split('\n');
  assert(+start > 0 && +end >= +start && +end <= linesOfStudy.length, id);
  const excerpt = linesOfStudy.slice(+start - 1, +end).map(line => line.replace(/^> /, '')).join(' ');
  assert(excerpt.includes(warrant), id + ' needs review against ' + file);
  const evidence = root + '/04-karma/' + file + '#L' + start + '-L' + end;
  return { id, source, relation, target, metadata: { voice, modality, evidence, warrant, excerpt } };
});

const graph = {
  id: 'vak-4.01-4.02a', nodes, edges,
  metadata: { source: root + '/workbooks/04-karma/' + workbook, review: 'review_pending' },
};
KnowledgeGraphSchema.parse(graph);
assert.equal(new Set(nodes.map(n => n.id)).size, nodes.length);
assert.equal(new Set(edges.map(e => e.id)).size, edges.length);
assert.equal(new Set(edges.map(e => [e.source, e.relation, e.target].join('/'))).size, edges.length);

// These constraints express our proposed reading. A failed check reopens
// the projection. Passing does not decide the interpretation.
function pairs(relation: string) {
  return edges.filter(e => e.relation === relation).map(e => [e.source, e.target].join('/')).sort();
}
assert.equal(edges.length, 16);
assert.deepEqual(pairs('is_born_from'), ['world_differentiation/karma']);
assert.deepEqual(pairs('concerns'), ['world_differentiation/both_worlds']);
assert.deepEqual(pairs('includes'), ['karma/after_willing', 'karma/cetana']);
assert.deepEqual(pairs('is'), ['cetana/mental']);
assert.deepEqual(pairs('produces'), ['cetana/bodily', 'cetana/verbal']);
assert.deepEqual(pairs('takes_form'), ['after_willing/bodily', 'after_willing/verbal']);
assert.deepEqual(pairs('classified_by'), ['bodily/basis', 'mental/origination', 'verbal/nature']);
assert.deepEqual(pairs('has_mode'), ['bodily/avijnapti', 'bodily/vijnapti', 'verbal/avijnapti', 'verbal/vijnapti']);
for (const edge of edges) {
  if (edge.relation === 'classified_by') assert.equal(edge.metadata.voice, 'Vaibhāṣikas reported in the Bhāṣya');
  if (edge.relation === 'has_mode') assert.equal(edge.metadata.voice, 'Bhāṣya');
}
// Omit the schema's default creation timestamp for reproducible output.
if (process.argv.includes('--html')) {
  const json = JSON.stringify(graph).replaceAll('<', '\\u003c');
  console.log(read('reader.template.html').replace('<!-- graph -->', () => json));
} else {
  console.log(JSON.stringify(graph, null, 2));
}
