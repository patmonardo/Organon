import { z } from 'zod';
import * as MF from '@sdk/sdsl/metaframe';
import { edge, graph_frame } from '@sdk/sdsl/graphframe';
import type { StudioApi } from '../../api.generated';
import { catalog, directory, links } from './supplier-coverage';

export const entities = [
  ...directory.map(({ id, name }) => ({ kind: 'Supplier', key: id, name })),
  ...catalog.map(name => ({ kind: 'Product', key: name, name })),
];
const tools = {
  suppliersFor: { argument: 'Product', field: 'product', returns: 'Supplier', project: 'supplier' },
  productsFrom: { argument: 'Supplier', field: 'supplier', returns: 'Product', project: 'product' },
} as const;
const reading = z.strictObject({
  tool: z.enum(['suppliersFor', 'productsFrom']), index: z.int().nonnegative(), tree: z.string(),
});

// Only the sample directory supplies grammar terminals. User input stays data.
const grammar = [
  'Question[TOOL=suppliersFor, ID=?x] -> AskSupplier Product[ID=?x]',
  "Question[TOOL=productsFrom, ID=?x] -> 'what' 'does' Supplier[ID=?x] Verb",
  "AskSupplier -> 'who' 'supplies' | 'who' 'offers' | 'which' 'suppliers' Verb",
  "Verb -> 'supply' | 'offer'",
  ...entities.map(({ name, kind }, index) => {
    const words = name.toLowerCase().replace(/\.$/, '').split(/\s+/);
    if (!words.every(w => /^[a-z]+$/.test(w))) throw new Error('Expected alphabetic sample names.');
    const full = words.map(word => "'" + word + "'").join(' ');
    const alias = kind === 'Supplier' && words.length > 1 ? " | '" + words[0] + "'" : '';
    return kind + '[ID=' + index + '] -> ' + full + alias;
  }),
].join('\n');

export async function interpretSupplier(api: Pick<StudioApi, 'logicframe'>, question: string) {
  if (typeof question !== 'string' || !question.trim() || question.length > 160) {
    throw new Error('Enter a supplier question of up to 160 characters.');
  }
  const split = await api.logicframe.tokenize({ text: question });
  if (!split.ok) throw split.error;
  const { tokens } = split.output;
  // Preserve the connection to each original occurrence, including punctuation
  // omitted from this particular grammar.
  const terminals = tokens.map(t => t.text.toLowerCase()).map((word, i, all) =>
    (word === '?' && i === all.length - 1) || (word === '.' && all[i - 1] === 'co') ? null : word);
  const words = terminals.filter(word => word !== null);
  if (!words.length || words.length > 64) throw new Error('Enter a short supplier question.');
  const parsed = await api.logicframe.parse({ grammar, tokens: words });
  if (!parsed.ok) throw parsed.error;
  const { readings } = parsed.output;
  if (!readings.length) throw new Error('Expected a product after “Who supplies” or a supplier after “What does”.');
  if (readings.length > 1) throw new Error('Ambiguous name. Use the full supplier name.');
  const { features, tree } = readings[0];
  const plan = bindSupplier(reading.parse({ tool: features.TOOL, index: features.ID, tree }));
  return { ...plan, tokens, terminals, words, grammar, features };
}

export function bindSupplier(parsed: z.infer<typeof reading>) {
  const entity = entities[parsed.index];
  const tool = tools[parsed.tool];
  if (entity?.kind !== tool.argument) throw new Error('The extracted entity does not fit the tool signature.');
  const offers = MF.tbl_def({
    supplier: MF.str(links.map(r => r.supplier)),
    product: MF.str(links.map(r => r.product)),
  });
  const program = MF.meta_frame(offers, MF.model('offers'), [
    MF.feature('bound', MF.col(tool.field).eq(entity.key)),
  ], MF.plan().select_where('bound').project('supplier', 'product'));
  // The topology grammar projects IDs from one hop. Bind the argument in SML
  // before building that graph. No words from the question enter the GQL.
  const query = 'MATCH (supplier)-[:OFFERS]->(product) RETURN ' + tool.project + '.id';
  return { ...parsed, entity, ...tool, program, query };
}

type Reading = ReturnType<typeof bindSupplier>;

export async function runSupplier(api: Pick<StudioApi, 'metaframe' | 'analytics'>, plan: Reading) {
  const bound = await api.metaframe.collect(plan.program);
  if (!bound.ok) throw bound.error;
  const id = (kind: string, key: unknown) => {
    const i = entities.findIndex(e => e.kind === kind && e.key === key);
    if (i < 0) throw new Error('Unknown entity in a returned offer.');
    return i;
  };
  const edges = bound.output.table.rows.map(row =>
    edge(id('Supplier', row.supplier), id('Product', row.product), 'OFFERS'));
  const graph = graph_frame(entities.map((_, i) => i), edges).stream_relationships();
  const result = await api.analytics.query({ graph, query: plan.query });
  if (!result.ok) throw result.error;
  const { receipt, jobId } = result.output;
  const { values, truncated } = receipt.result;
  // Check all endpoints independently against the original relation.
  const expected = links.filter(r => r[plan.field] === plan.entity.key)
    .map(r => String(id(plan.returns, r[plan.project])));
  if (truncated || values.length !== expected.length || new Set(values).size !== values.length ||
      values.some(v => !expected.includes(v)) || edges.some(e =>
        (plan.field === 'product' ? e.target : e.source) !== plan.index)) {
    throw new Error('The returned IDs disagree with the sample offers.');
  }
  return { answers: values.map(v => ({ id: v, name: entities[Number(v)].name })),
    edges, admitted: bound.output.admitted, receipt, jobId };
}
