// Studio compares both orders of image and composition. The live check
// independently computes each Token predicate, its image and its preimage.
import { z } from 'zod';
import * as BF from '@sdk/sdsl/baseframe';
import * as MF from '@sdk/sdsl/metaframe';

const id = z.string().min(1).brand<'Token'>();
const word = z.string().min(1).brand<'Word'>();
const score = z.union([z.literal(0), z.literal(1), z.literal(2)]);
const token = z.strictObject({ id, word, first: score, second: score });
const judgment = z.strictObject({ id, word, a: z.boolean(), b: z.boolean(), selected: z.boolean() });
export const baseFrame = z.array(token).min(1).refine(
  rows => new Set(rows.map(row => row.id)).size === rows.length, 'A Token ID must be unique.',
);
export type Base = z.infer<typeof baseFrame>;
type Judgment = Omit<z.infer<typeof judgment>, 'selected'>;

export const readings = baseFrame.parse([
  { id: 't1', word: 'concept',   first: 2, second: 2 },
  { id: 't2', word: 'judgment',  first: 2, second: 1 },
  { id: 't3', word: 'judgment',  first: 0, second: 2 },
  { id: 't4', word: 'syllogism', first: 2, second: 0 },
  { id: 't5', word: 'form',      first: 1, second: 2 },
  { id: 't6', word: 'meaning',   first: 1, second: 1 },
]);

export const operations = {
  intersection: { symbol: '∩', keep: (a: boolean, b: boolean) => a && b },
  union:        { symbol: '∪', keep: (a: boolean, b: boolean) => a || b },
  difference:   { symbol: '∖', keep: (a: boolean, b: boolean) => a && !b },
  symmetric:    { symbol: '△', keep: (a: boolean, b: boolean) => a !== b },
};
export type Design = {
  model: 'Token' | 'Word' | 'Mixed';
  minimum: 1 | 2;
  plan: keyof typeof operations;
};
export const initialDesign: Design = { model: 'Token', minimum: 2, plan: 'intersection' };

// A and B must share a carrier. Taking the image under word can give one
// element two different witnesses, one for each predicate.
function extension<K>(rows: Judgment[], key: (row: Judgment) => K, plan: Design['plan']) {
  const universe = new Set(rows.map(key));
  const a = new Set(rows.filter(r => r.a).map(key));
  const b = new Set(rows.filter(r => r.b).map(key));
  const members = [...universe].map(value => ({
    value, a: a.has(value), b: b.has(value),
    selected: operations[plan].keep(a.has(value), b.has(value)),
  }));
  return { members, result: new Set(members.filter(m => m.selected).map(m => m.value)) };
}

export function markReadings(base: Base, minimum: Design['minimum']) {
  return base.map(({ id, word, first, second }) =>
    ({ id, word, a: first >= minimum, b: second >= minimum }));
}

export function metaFrame({ model, minimum, plan }: Design) {
  const { symbol } = operations[plan];
  const left = model === 'Word' ? 'Word' : 'Token';
  const right = model === 'Token' ? 'Token' : 'Word';
  const a = left === 'Word' ? '(image word A)' : 'A';
  const b = right === 'Word' ? '(image word B)' : 'B';
  const refusal = left === right ? null
    : `Set<${left}> ${symbol} Set<${right}> requires a common element type.`;
  const signature = refusal ? 'Set<α> × Set<α> → Set<α>' : `Set<${left}> × Set<${left}> → Set<${left}>`;
  const rsx = `(metaframe Readings
  (model Token (key id) (word Token -> Word)
    (first Score) (second Score))
  (feature A (t Token) (>= (first t) ${minimum}))
  (feature B (t Token) (>= (second t) ${minimum}))
  (plan (${plan} ${a} ${b})))
;; ${signature}`;

  // Compare the two well-typed orders even when the proposed Plan fails.
  // A refused Plan has no extension. An admitted Plan may have zero members.
  function process(base: Base) {
    const rows = markReadings(base, minimum);
    const tokens = extension(rows, r => r.id, plan);
    const words = extension(rows, r => r.word, plan);
    function trace(keep: (row: Judgment) => boolean) {
      const selected = rows.filter(keep);
      const values = new Set(selected.map(r => r.word));
      const witnesses = rows.filter(r => values.has(r.word));
      return {
        members: new Set(selected.map(r => r.id)), values,
        preimage: new Set(witnesses.map(r => r.id)),
        extra: witnesses.filter(r => !keep(r)),
      };
    }
    const traces = { a: trace(r => r.a), b: trace(r => r.b), selected: trace(r => tokens.result.has(r.id)) };
    const image = traces.selected.values;
    const differences = words.members.filter(m => image.has(m.value) !== m.selected);
    const current = refusal ? null : model === 'Token' ? tokens : words;
    return { rows, current, image, words: words.result, differences, traces };
  }
  return { model, minimum, plan, symbol, signature, rsx, refusal, process };
}

function columns(base: Base) {
  return {
    id: BF.str(base.map(t => t.id)), word: BF.str(base.map(t => t.word)),
    first: BF.i64(base.map(t => t.first)), second: BF.i64(base.map(t => t.second)),
  };
}

export function matchTokens(base: Base) {
  const nodes = BF.tbl_def({ ...columns(base), label: BF.str(base.map(() => 'Token')) });
  return BF.gql_return(BF.knowledge_graph(nodes), BF.matching(BF.node('t').with_label('Token')),
    ...Object.keys(token.shape).map(field => BF.gql_col('t', field).alias(field)));
}

export function markTokens(base: Base, minimum: Design['minimum'], plan: Design['plan']) {
  const terms = MF.tbl_def(columns(base));
  return MF.meta_frame(terms, MF.tagger('readings', 'noun'), [
    MF.feature('a', MF.col('first').ge(minimum)),
    MF.feature('b', MF.col('second').ge(minimum)),
    MF.feature('selected', MF.set_op(plan, 'a', 'b')),
  ], MF.plan().image('id', 'word', 'a', 'b', 'selected').project('id', 'word', 'a', 'b', 'selected'));
}

type Reply<T> = Promise<{ ok: true; output: T } | { ok: false; error: unknown }>;
type Ports = {
  collectBase: (program: BF.Program) => Reply<BF.Result>;
  collect: (program: MF.Program) => Reply<MF.Result>;
};

// Check the complete population by identity. Neither query order nor repeated
// spelling is evidence that two observations are the same Token.
export async function checkReadings(ports: Ports, base: Base, design: Design) {
  const match = await ports.collectBase(matchTokens(base));
  if (!match.ok) throw match.error;
  const bound = baseFrame.parse(match.output.table.rows);
  const byId = new Map(bound.map(t => [t.id, t]));
  if (bound.length !== base.length || base.some(t => {
    const r = byId.get(t.id);
    return !r || r.word !== t.word || r.first !== t.first || r.second !== t.second;
  })) throw new Error('BaseFrame returned different observations.');

  const program = markTokens(bound, design.minimum, design.plan);
  const reply = await ports.collect(program);
  if (!reply.ok) throw reply.error;
  const { table, admitted, refused } = reply.output;
  if (refused.length || ['a', 'b', 'selected'].some(name => !admitted.includes(name))) {
    throw new Error(refused[0]?.ground ?? 'MetaFrame did not admit both readings and their composition.');
  }
  const rows = z.array(judgment).parse(table.rows);
  const actual = new Map(rows.map(t => [t.id, t]));
  const { rows: expected, traces } = metaFrame(design).process(base);
  if (expected.length !== rows.length || expected.some(t => {
    const r = actual.get(t.id);
    return !r || r.word !== t.word || r.a !== t.a || r.b !== t.b
      || r.selected !== operations[design.plan].keep(t.a, t.b);
  })) throw new Error('The Kernel and Studio disagree on the Token judgments.');
  const same = (expected: ReadonlySet<string>, values: string[]) =>
    expected.size === values.length && new Set(values).size === values.length && values.every(v => expected.has(v));
  for (const key of ['a', 'b', 'selected'] as const) {
    const image = reply.output.images?.find(entry => entry.predicate === key);
    if (!image || !same(traces[key].values, image.values) || !same(traces[key].preimage, image.preimage)) {
      throw new Error('The Kernel and Studio disagree on the image or preimage of ' + key + '.');
    }
  }
  return { base: match.output, program, meta: reply.output };
}
