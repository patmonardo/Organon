// Only the fixed Workbook files and paired study supply the projection.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { TopicModelSchema } from '../../../../../../agent/src/schema/topic';

const root = 'reality/src/logos/kosa-logic';
export const folder = `${root}/workbooks/loka-3.27`;
const id = 'vak-3.27';

export function readProjection(checkout: string) {
  const read = (file: string) => readFileSync(/* turbopackIgnore: true */ resolve(
    /* turbopackIgnore: true */ checkout, folder, file), 'utf8').replace(/\r\n/g, '\n');

  function unit(file: string, label: string, origin: 'synthetic' | 'reflective') {
    const quotes = [...read(file).matchAll(/^> (.+(?:\n> .+)*)$/gm)];
    assert.equal(quotes.length, 1, `Expected one summary in ${file}`);
    const key = `${id}.${label}`;
    return {
      id: key,
      claim: { id: `${key}.claim`, statement: quotes[0][1].replace(/\n> /g, ' ') },
      provenance: { id: `${key}.source`, origin, sources: [`${folder}/${file}`] },
      status: 'hypothesis',
      tags: [label, 'review_pending'],
    };
  }

  const nodes = new Map<string, { id: string; type: string; label: string }>();
  const edges = new Map<string, { id: string; source: string; target: string; relation: string }>();
  function node(label: string, type: 'concept' | 'entity') {
    const key = `${id}.${type}.${label}`;
    nodes.set(key, { id: key, label, type });
    return key;
  }
  function link(source: string, relation: string, target: string) {
    const key = `${source}/${relation}/${target}`;
    if (relation !== 'KindOf') assert(!edges.has(key), `Duplicate ${key}`);
    edges.set(key, { id: key, source, relation, target });
  }

  // Read the small, deliberately restricted table in CONCEPT.md.
  const table = read('CONCEPT.md').split('## Relations\n')[1]?.split('\n## ')[0];
  assert(table, 'Missing Relations section');
  const rows = table.split('\n').filter(line => line.startsWith('|')).slice(2);
  for (const row of rows) {
    const cells = row.split('|').map(cell => cell.trim());
    assert.equal(cells.length, 5, row);
    const [, from, to, examples] = cells;
    const a = node(from, 'concept');
    const b = node(to, 'concept');
    link(a, 'AllowsTransition', b);
    for (const pair of examples.split(/,\s*/)) {
      const match = /^([a-z_]+)\s*→\s*([a-z_]+)$/.exec(pair);
      assert(match, pair);
      const x = node(match[1], 'entity');
      const y = node(match[2], 'entity');
      link(x, 'KindOf', a);
      link(y, 'KindOf', b);
      link(x, 'MemberTransition', y);
    }
  }

  // Check the projection against §8. Six Essences has no selected pair here.
  const study = read('../../03-loka/VAK_3.27.md');
  for (const relation of ['AllowsTransition', 'MemberTransition', 'KindOf']) {
    const line = study.split('\n').find(s => s.startsWith(`${relation} =>`));
    assert(line, `Missing valuation for ${relation}`);
    const expected = new Set([...line.matchAll(/\((\w+),(\w+)\)/g)].map(([, a, b]) => `${a},${b}`));
    const actual = new Set<string>();
    function term(key: string) {
      const { label, type } = nodes.get(key)!;
      return label + (type === 'concept' ? '_type' : '_member');
    }
    for (const edge of edges.values()) {
      if (edge.relation === relation) actual.add(`${term(edge.source)},${term(edge.target)}`);
    }
    if (relation === 'KindOf') {
      for (const pair of actual) assert(expected.has(pair), `Unwitnessed classification ${pair}`);
    } else {
      assert(expected.size > 0);
      assert.deepEqual(actual, expected, relation);
    }
  }

  const topic = {
    identity: { id, name: read('WORKBOOK.md').split('\n')[0].replace(/^# /, '') },
    corpusRef: `${root}/03-loka/VAK_3.27.md`,
    topics: [{
      id, label: 'VAK 3.27',
      knowledgeUnits: [
        unit('WORKBOOK.md', 'bhasya-summary', 'synthetic'),
        unit('IDEA.md', 'organon-proposal', 'reflective'),
      ],
    }],
    graph: {
      id, nodes: [...nodes.values()], edges: [...edges.values()],
      metadata: { source: `${folder}/CONCEPT.md`, review: 'review_pending' },
    },
  };

  // Validate without baking Zod's runtime timestamps into the generated module.
  TopicModelSchema.parse(topic);
  const review = read('IDEA.md').split('## Review of the Method')[1]?.split('## ')[0];
  assert(review, 'Missing editorial review');
  const judgment = Object.fromEntries(
    [...review.matchAll(/^\| (\w+) \| ([^|\n]+) \|$/gm)]
      .filter(([, key]) => key !== 'Field')
      .map(([, key, value]) => [key, value]),
  );
  for (const key of ['statement', 'rationale', 'affected', 'consequence']) assert(judgment[key], key);
  assert.equal(judgment.proposedMethod, 'MemberTransition');
  return { topic, judgment };
}
