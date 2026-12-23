import { frameScript } from '../frame-script';
import { Expr, Operator, name, type Expression } from '../dataframe';
import { Pos, SetOperation, feature, len_chars, meta_frame, model, plan, set_op, tagger } from './functions';

export { Script } from '../frame-script';

export const initialScript = `const terms = tbl_def({
  id: i64([1, 2, 3]),
  token: str(["concept", "judgment", "syllogism"]),
});

const result = meta_frame(
  terms,
  tagger("terms", "noun"),
  [
    feature("token_len", len_chars("token")),
    feature("is_long", col("token_len").gt(7)),
    feature("lemma_len", len_chars("lemma")),
    feature("verb_flag", col("id").gt(0), "verb"),
  ],
  plan().select_where("is_long")
    .project("id", "token", "token_len"),
);`;

// One inline source and one Model–Feature–Plan composition. Parse data only.
export function parseScript(text: string) {
  const { peek, take, identifier, scalar, literal, table, list, fail } = frameScript(text);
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
  function mark() {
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
    return feature(key, expr, constraint);
  }
  take('const');
  const source = identifier();
  take('='); take('tbl_def'); take('(');
  const frame = table();
  take(')');
  if (peek() === ';') take();
  if (peek() === 'const') {
    take();
    if (identifier() === source) fail('Duplicate source name');
    take('=');
  }
  take('meta_frame'); take('('); take(source); take(',');
  const plain = peek() === 'model';
  take(plain ? 'model' : 'tagger'); take('(');
  const id = field();
  if (!plain) take(',');
  const spec = plain ? model(id) : tagger(id, pos());
  take(')'); take(','); take('[');
  const features = list(']', mark);
  take(','); take('plan'); take('('); take(')'); take('.');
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
  if (peek() === ',') take();
  take(')');
  if (peek() === ';') take();
  if (peek()) fail('Unexpected statement after meta_frame');
  return meta_frame(frame, spec, features, output);
}
