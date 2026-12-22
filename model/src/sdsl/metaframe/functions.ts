import { Feature, Plan, Program, Tagger, type Pos } from '@organon/logic/dist/schema/metaframe.js';
import { Expr, type Program as Frame } from '../dataframe';

export * from '@organon/logic/dist/schema/metaframe.js';
export { tbl_def, i64, f64, str, bool, col, lit } from '../dataframe/functions';

export function tagger(id: string, pos: Pos) { return Tagger.parse({ id, pos }); }
export function len_chars(column: string) { return { len_chars: column }; }

export function feature(name: string, calculation: Expr | ReturnType<typeof len_chars>, pos?: Pos) {
  const expr = calculation instanceof Expr ? calculation.expression : calculation;
  return Feature.parse(pos !== undefined ? { name, expr, pos } : { name, expr });
}

function projection(predicate?: string) {
  return {
    project(...columns: string[]) {
      return Plan.parse(predicate !== undefined ? { select_where: predicate, project: columns } : { project: columns });
    },
  };
}

export function plan() {
  return { ...projection(), select_where: (predicate: string) => projection(predicate) };
}

export function meta_frame(source: Frame, model: Program['model'], features: Feature[], plan: Program['plan']) {
  if (source.steps.length) throw new Error('MetaFrame requires an inline source table');
  return Program.parse({ columns: source.columns, model, features, plan });
}
