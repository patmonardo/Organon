import { z } from 'zod';

const column = z.object({
  name: z.string().min(1),
  dtype: z.string().min(1),
  values: z.array(z.number().finite().nullable()).length(3),
});
const pair = z.tuple([column, column]);
const calculation = z.object({ series: z.tuple([column]), scalar: pair, broadcast: pair, paired: pair });

// The lesson is a rectangular, recorded experiment. Never recompute its
// numbers in the browser or silently substitute data for a missing operand.
export const ArithmeticRecording = z.object({
  engine: z.string().min(1),
  rolls: pair,
  sizes: pair,
  fixed: z.number().positive(),
  results: z.object({
    add: calculation, sub: calculation, mul: calculation,
    div: calculation, floordiv: calculation, rem: calculation,
  }),
}).refine(({ rolls, sizes, results }) =>
  rolls[0].name !== rolls[1].name &&
  sizes.every((c, i) => c.name === rolls[i].name && c.values.every(v => v !== null && v > 0)) &&
  Object.values(results).every(modes => Object.values(modes).every(columns =>
    columns.every((c, i) => c.name === rolls[i].name &&
      c.values.every((v, j) => (v === null) === (rolls[i].values[j] === null))))),
'The recorded calculations must preserve column names and missing inputs.');

export type ArithmeticStudy = z.infer<typeof ArithmeticRecording>;
export type NumericColumn = z.infer<typeof column>;

const summary = z.object({
  included: z.array(z.string()),
  rows: z.number().int().nonnegative(),
  known: z.number().int().nonnegative(),
  total: z.number().int().nonnegative(),
  average: z.number().finite().nullable(),
});
const comparison = z.object({
  method: z.enum(['gt_eq', 'gt', 'eq', 'neq', 'lt', 'lt_eq']),
  threshold: z.union([z.literal(14), z.literal(30)]),
  mask: z.array(z.boolean().nullable()).length(6),
  filter: summary,
  remove: summary,
});

export const SelectionRecording = z.object({
  engine: z.string().min(1),
  batches: z.array(z.string().min(1)).length(6),
  rolls: z.array(z.number().int().nonnegative().nullable()).length(6),
  cases: z.array(comparison).length(12),
}).refine(({ batches, rolls, cases }) =>
  new Set(batches).size === batches.length &&
  new Set(cases.map(c => c.method + c.threshold)).size === cases.length &&
  cases.every(c => c.mask.every((v, i) => (v === null) === (rolls[i] === null)) &&
    (['filter', 'remove'] as const).every(action => {
      const result = c[action];
      const expected = batches.filter((_, i) => (c.mask[i] === true) === (action === 'filter'));
      return result.rows === expected.length && result.included.length === expected.length &&
        result.included.every((batch, i) => batch === expected[i]) &&
        result.known === expected.filter(batch => rolls[batches.indexOf(batch)] !== null).length &&
        (result.average === null) === (result.known === 0);
    })),
'Each comparison must align the mask and both results with the recorded batches.');

export type SelectionStudy = z.infer<typeof SelectionRecording>;

const measuredLabel = z.object({
  label: z.string().nullable(),
  chars: z.number().int().nonnegative().nullable(),
  bytes: z.number().int().nonnegative().nullable(),
});
const labelStage = z.object({
  rows: z.array(measuredLabel).length(6),
  groups: z.array(z.object({ label: z.string().nullable(), batches: z.number().int().positive() })),
  distinct: z.number().int().positive(),
}).refine(({ rows, groups, distinct }) =>
  distinct === groups.length && new Set(groups.map(g => g.label)).size === distinct &&
  groups.reduce((n, group) => n + group.batches, 0) === rows.length &&
  groups.every(group => rows.filter(row => row.label === group.label).length === group.batches) &&
  rows.every(row => row.label === null
    ? row.chars === null && row.bytes === null
    : row.chars === Array.from(row.label).length && row.bytes === new TextEncoder().encode(row.label).length),
'The recorded lengths and counts must agree with the exact label strings.');

export const LabelRecording = z.object({
  engine: z.string().min(1),
  raw: labelStage,
  trimmed: labelStage,
  lower: labelStage,
  normalized: labelStage,
}).refine(({ raw, trimmed, lower, normalized }) => raw.rows.every(({ label }, i) =>
  [trimmed, lower, normalized].every(stage => (stage.rows[i].label === null) === (label === null))),
'Cleaning must preserve the position of missing values.');

export type LabelStudy = z.infer<typeof LabelRecording>;

const quantity = z.number().int().nonnegative();
export const NestedRecording = z.object({
  engine: z.string().min(1),
  prices: z.tuple([quantity, quantity]),
  rows: z.array(z.object({
    items: z.array(z.enum(['plain', 'seeded'])),
    counts: z.tuple([quantity, quantity]),
    receipt: z.object({ plain: quantity, seeded: quantity, total: quantity }),
  })).min(1),
}).refine(({ rows, prices }) => rows.every(({ items, counts, receipt }) =>
  items.filter(item => item === 'plain').length === counts[0] &&
  items.filter(item => item === 'seeded').length === counts[1] &&
  receipt.plain === counts[0] && receipt.seeded === counts[1] &&
  receipt.total === counts[0] * prices[0] + counts[1] * prices[1]),
'Each order must agree with its counts, named fields and total.');

export type NestedStudy = z.infer<typeof NestedRecording>;

const answer = z.boolean().nullable();
const id = z.number().int();
export const DoctrineRecordings = z.object({
  types: z.object({
    orders: z.array(z.object({ plain: id, seeded: id, named: id, prices_2_3: id, prices_3_2: id })).min(1),
    fields: z.array(z.object({ name: z.string(), source: z.string(), catalog: z.string(),
      reconstructed: z.string().nullable(), preserved: z.boolean() })).min(1),
  }),
  clock: z.object({
    rows: z.array(z.object({ raw: z.string().nullable(), missing: z.boolean(), rejected: z.boolean(),
      scale_first_ns: z.number().nullable(), subtract_first_ns: z.number().nullable() })).min(1),
  }),
  predicates: z.object({
    rows: z.array(z.object({ event: id, a: answer, b: answer, both: answer, either: answer, exactly_one: answer })).min(1),
  }),
  scope: z.object({
    runs: z.array(z.object({ run: z.string(), events: id, every_event: answer, same_detector: answer,
      a_always: answer, b_always: answer, nonempty_coverage: answer })).min(1),
    readings: z.array(z.object({ run: z.string(), event: id, eligible: z.boolean(), a: answer, b: answer })).min(1),
  }),
  windows: z.object({
    groups: z.record(z.string(), z.object({ events: id, run_mean: z.number() })),
    window_rows: z.array(z.object({ event: id, run: z.string(), tick: id, signal: id, run_mean: z.number(),
      deviation: z.number(), above: z.boolean(), previous_event: id.nullable() })).min(1),
  }).refine(w => w.window_rows.every(row => w.groups[row.run]?.run_mean === row.run_mean),
    'Window means must match the recorded groups'),
});
export type DoctrineStudies = z.infer<typeof DoctrineRecordings>;
