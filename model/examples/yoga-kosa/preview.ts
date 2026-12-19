// Read the existing Karma projection on stdin. Keep the three selected links
// in Workbook order, including both claims that share one warrant.
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { z } from 'zod';

const text = z.string().min(1);
const graph = z.object({
  id: z.literal('vak-4.01-4.02a'),
  metadata: z.object({ review: z.literal('review_pending'), source: text }),
  nodes: z.array(z.object({ id: text, label: text })),
  edges: z.array(z.object({
    id: text, source: text, relation: text, target: text,
    metadata: z.object({ voice: text, modality: text, evidence: text, warrant: text, excerpt: text }),
  })),
}).parse(JSON.parse(readFileSync(0, 'utf8')));

const terms = new Map(graph.nodes.map(n => [n.id, n.label]));
const claims = graph.edges.filter(e => e.source === 'cetana').map(edge => {
  assert(['literal_translation', 'study_translation'].includes(edge.metadata.modality), edge.id);
  const subject = terms.get(edge.source);
  const object = terms.get(edge.target);
  assert(subject && object && edge.metadata.excerpt.includes(edge.metadata.warrant), edge.id);
  return { id: edge.id, subject, predicate: edge.relation, object, ...edge.metadata };
});
assert.deepEqual(claims.map(c => c.id), [3, 4, 5].map(n => 'karma-401-action-c' + n));

const source = 'reality/src/logos/kosa-logic/workbooks/04-karma/OPENING-DISTILLATION.md';
const paragraphs = readFileSync(source, 'utf8').replaceAll('\r\n', '\n').split('\n\n');
function paragraph(start: string) {
  const matches = paragraphs.filter(p => p.startsWith(start));
  assert.equal(matches.length, 1, 'Check the Distillation passage beginning ' + start);
  return matches[0].replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replaceAll('\n', ' ');
}
const distillation = {
  source,
  question: paragraph('The [editor]'),
  reading: paragraph('The two questions'),
};
const study = { workbook: graph.metadata.source, claims, distillation };
const page = readFileSync(new URL('./review.html.in', import.meta.url), 'utf8');
console.log(page.replace('<!-- study -->', () => JSON.stringify(study).replaceAll('<', '\\u003c')));
