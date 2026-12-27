import { frameScript, Script } from '../frame-script';
import { Expr, Operator, name, type Expression } from '../dataframe';
import { revise, type Edit } from './revise';
import {
  type Feature, type Plan, type Model, Program, Pos, SetOperation,
  bind, col, feature, i64, len_chars, logic, model, plan, set_op, str, tagger, tbl_def,
} from './functions';

export { Script };

// One inline source and one Model–Feature–Plan composition. Parse data only.
function readScript(text: string) {
  const { offset, end, peek, take, identifier, scalar, literal, table, list, fail } = frameScript(text);
  const field = () => name.parse(scalar());
  const pos = () => Pos.parse(scalar());
  function calculation() {
    if (peek() === 'set_op') {
      take(); take('(');
      const op = SetOperation.parse(scalar());
      take(',');
      const left = field();
      take(',');
      const right = field();
      take(')');
      return set_op(op, left, right);
    }
    if (peek() === 'len_chars') {
      take(); take('(');
      const column = field();
      take(')');
      return len_chars(column);
    }
    take('col'); take('(');
    const column = field();
    take(')');
    const ops: Expression['ops'] = [];
    while (peek() === '.') {
      take('.');
      const op = Operator.parse(identifier());
      take('(');
      const value = literal() ?? fail('Expected a non-null operand');
      take(')');
      ops.push({ op, value });
    }
    return new Expr({ column, ops });
  }
  const marks: { start: number; end: number; comma?: number }[] = [];
  function mark() {
    const start = offset();
    take('feature'); take('(');
    const key = field();
    take(',');
    const expr = calculation();
    let constraint: Pos | undefined;
    if (peek() === ',') {
      take(',');
      if (peek() !== ')') constraint = pos();
    }
    take(')');
    marks.push({ start, end: end(), comma: peek() === ',' ? offset() : undefined });
    return feature(key, expr, constraint);
  }
  take('const');
  const source = identifier();
  take('='); take('tbl_def'); take('(');
  const frame = table();
  take(')');
  if (peek() === ';') take();
  function declaration(previous?: string) {
    if (peek() !== 'const') return;
    take();
    const key = identifier();
    if (key === source || key === previous) fail('Duplicate declaration ' + key);
    take('=');
    return key;
  }
  const variable = declaration();
  const standalone = peek() === 'logic';
  if (standalone) {
    if (!variable) fail('Give the Logic a name before binding it');
    take('logic'); take('(');
  } else {
    take('meta_frame'); take('('); take(source); take(',');
  }
  const modelStart = offset();
  const plain = peek() === 'model';
  take(plain ? 'model' : 'tagger'); take('(');
  const id = field();
  if (!plain) take(',');
  const spec = plain ? model(id) : tagger(id, pos());
  take(')');
  const modelEnd = end();
  take(','); take('[');
  const features = list(']', mark);
  take(',');
  const planStart = offset();
  take('plan'); take('('); take(')'); take('.');
  const builder = plan();
  let query: Pick<typeof builder, 'project' | 'image' | 'relation'> = builder;
  if (peek() === 'select_where') {
    take(); take('(');
    query = builder.select_where(field());
    take(')'); take('.');
  }
  let projection: Pick<typeof builder, 'project'> = query;
  if (peek() === 'image' || peek() === 'relation') {
    const map = peek() === 'image' ? query.image : query.relation;
    take(); take('(');
    const input = field();
    take(',');
    const output = field();
    take(',');
    projection = map(input, output, ...list(')', field));
    take('.');
  }
  take('project'); take('(');
  const output = projection.project(...list(')', field));
  const planEnd = end();
  if (peek() === ',') take();
  take(')');
  if (peek() === ';') take();
  if (standalone) {
    declaration(variable);
    take('bind'); take('('); take(source); take(','); take(variable); take(')');
    if (peek() === ';') take();
  }
  if (peek()) fail('Unexpected statement after MetaFrame program');
  return { program: bind(frame, logic(spec, features, output)), marks, modelStart, modelEnd, planStart, planEnd };
}

export function parseScript(text: string) {
  return readScript(text).program;
}

const args = (...values: (string | number | boolean)[]) => values.map(v => JSON.stringify(v)).join(', ');

function writeModel(m: Model) {
  return 'pos' in m ? 'tagger(' + args(m.id, m.pos) + ')' : 'model(' + args(m.id) + ')';
}

export function formatCalculation(expr: Feature['expr']) {
  return 'len_chars' in expr ? 'len_chars(' + args(expr.len_chars) + ')'
    : 'set_op' in expr ? 'set_op(' + args(expr.set_op, expr.left, expr.right) + ')'
    : 'col(' + args(expr.column) + ')' + expr.ops.map(({ op, value }) => '.' + op + '(' + args(value) + ')').join('');
}

function writeFeature({ name, expr, pos }: Feature) {
  return 'feature(' + args(name) + ', ' + formatCalculation(expr) + (pos ? ', ' + args(pos) : '') + ')';
}

function writePlan({ select_where, image, project }: Plan) {
  const filter = select_where ? '.select_where(' + args(select_where) + ')' : '';
  const map = image ? (image.relation ? '.relation(' : '.image(') + args(image.input, image.output, ...image.predicates) + ')' : '';
  return 'plan()' + filter + map + (map || filter ? '\n    ' : '') + '.project(' + args(...project) + ')';
}

/** Render a typed program for the Studio workspace, including its inline source. */
export function formatScript(program: Program) {
  const { columns, model, features, plan } = Program.parse(program);
  return Script.parse([
    'const terms = tbl_def({',
    ...columns.map(c => '  ' + c.name + ': ' + c.dtype + '([' + c.values.map(v => JSON.stringify(v)).join(', ') + ']),'),
    '});', '', 'const design = logic(',
    '  ' + writeModel(model) + ',', '  [',
    ...features.map(f => '    ' + writeFeature(f) + ','),
    '  ],', '  ' + writePlan(plan) + ',', ');', '', 'const result = bind(terms, design);',
  ].join('\n'));
}

// Keep the handwritten table, bindings and unaffected declarations in place.
// Apply changes from right to left so every span refers to the original text.
export function editScript(text: string, edit: Edit) {
  const { program, marks, modelStart, modelEnd, planStart, planEnd } = readScript(text);
  const next = revise(program, edit);
  function replace(start: number, end: number, value: string) {
    text = text.slice(0, start) + value + text.slice(end);
  }
  if (edit.component === 'model') {
    replace(modelStart, modelEnd, writeModel(next.model));
  } else if (edit.component === 'feature' && !edit.feature) {
    const mark = marks[edit.index];
    if (mark.comma !== undefined) replace(mark.comma, mark.comma + 1, '');
    replace(mark.start, mark.end, '');
  } else if (edit.component === 'feature' && edit.index === marks.length) {
    const last = marks[marks.length - 1];
    replace(last.end, last.end, ',\n    ' + writeFeature(next.features[edit.index]));
  } else {
    const plan = writePlan(next.plan);
    if (plan !== writePlan(program.plan)) replace(planStart, planEnd, plan);
    for (let i = marks.length - 1; i >= 0; i--) {
      const feature = writeFeature(next.features[i]);
      if (feature !== writeFeature(program.features[i])) replace(marks[i].start, marks[i].end, feature);
    }
  }
  parseScript(text);
  return text;
}

// The opening example is built with the same SDK as any other caller.
export const initialScript = formatScript(bind(
  tbl_def({ id: i64([1, 2, 3]), token: str(['concept', 'judgment', 'syllogism']) }),
  logic(tagger('terms', 'noun'), [
    feature('token_len', len_chars('token')),
    feature('is_long', col('token_len').gt(7)),
    feature('lemma_len', len_chars('lemma')),
    feature('verb_flag', col('id').gt(0), 'verb'),
  ], plan().select_where('is_long').project('id', 'token', 'token_len')),
));
