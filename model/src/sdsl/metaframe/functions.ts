import { Logic, Feature, Plan, Program, Tagger, type Pos, type SetOperation } from './schema';
import { Expr, type Program as Frame } from '../dataframe';

export * from './schema';
export { tbl_def, i64, f64, str, bool, col, lit } from '../dataframe/functions';

export function model(id: string) { return { id }; }
export function tagger(id: string, pos: Pos) { return Tagger.parse({ id, pos }); }
export function len_chars(column: string) { return { len_chars: column }; }

export function set_op(op: SetOperation, left: string, right: string) {
  return { set_op: op, left, right };
}

export function feature(name: string, calculation: Expr | ReturnType<typeof len_chars | typeof set_op>, pos?: Pos) {
  const expr = calculation instanceof Expr ? calculation.expression : calculation;
  return Feature.parse(pos !== undefined ? { name, expr, pos } : { name, expr });
}

function projection(steps: Omit<Program['plan'], 'project'>) {
  return {
    project(...columns: string[]) {
      return Plan.parse({ ...steps, project: columns });
    },
  };
}

function mapping(steps: Pick<Program['plan'], 'select_where'>) {
  return {
    ...projection(steps),
    relation(input: string, output: string, ...predicates: string[]) {
      return projection({ ...steps, image: { input, output, predicates, relation: true } });
    },
    image(input: string, output: string, ...predicates: string[]) {
      return projection({ ...steps, image: { input, output, predicates } });
    },
  };
}

export function plan() {
  return { ...mapping({}), select_where: (predicate: string) => mapping({ select_where: predicate }) };
}

export function logic(model: Logic['model'], features: Feature[], plan: Plan) {
  return Logic.parse({ model, features, plan });
}

export function bind(source: Frame, { model, features, plan }: Logic) {
  if (source.steps.length) throw new Error('MetaFrame requires an inline source table');
  return Program.parse({ columns: source.columns, model, features, plan });
}

export function meta_frame(source: Frame, model: Logic['model'], features: Feature[], plan: Plan) {
  return bind(source, { model, features, plan });
}
