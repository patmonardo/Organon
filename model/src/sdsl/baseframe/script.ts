import { frameScript } from '../frame-script';
import {
  asc, desc, gql_col, gql_return, gql_return_distinct, gql_where, incoming, knowledge_graph,
  limit, matching, node, order_by, outgoing, type Program,
} from './functions';

export { Script } from '../frame-script';
export const initialScript = `const nodes = tbl_def({
  id: str(["t1", "t2", "run"]),
  label: str(["Token", "Token", "Lemma"]),
  form: str(["runs", "ran", "run"]),
});
const links = tbl_def({
  id: str(["a", "b", "c"]),
  source: str(["t1", "t1", "t2"]),
  target: str(["run", "run", "run"]),
  kind: str(["HAS_LEMMA", "HAS_LEMMA", "HAS_LEMMA"]),
});
const graph = knowledge_graph(nodes, links);
const path = matching(node("t").with_label("Token"), [
  outgoing("r", node("m").with_label("Lemma"))
    .with_type("HAS_LEMMA"),
]);
const result = gql_return(graph, path,
  gql_col("t", "form").alias("token"),
  gql_col("r", "id").alias("link"),
  gql_col("m", "form").alias("lemma"),
);`;

export function parseScript(text: string): Program {
  const { peek, take, fail, identifier, scalar, list, table } = frameScript(text);
  const tables = new Map<string, ReturnType<typeof table>>();
  const graphs = new Map<string, ReturnType<typeof knowledge_graph>>();
  const paths = new Map<string, ReturnType<typeof matching>>();

  function string() {
    const value = scalar();
    return typeof value === 'string' ? value : fail('Expected a string');
  }
  function read<T>(bindings: Map<string, T>, kind: string) {
    const key = identifier();
    return bindings.get(key) ?? fail('Unknown ' + kind + ' ' + key);
  }
  function argument() {
    take('(');
    const value = string();
    take(')');
    return value;
  }
  function vertex() {
    take('node');
    let value = node(argument());
    while (peek() === '.') {
      take('.');
      const method = identifier();
      if (method === 'with_label') value = value.with_label(argument());
      else if (method === 'with_identity') value = value.with_identity(argument());
      else if (method === 'with_property') {
        take('(');
        const name = string();
        take(',');
        value = value.with_property(name, scalar());
        take(')');
      } else fail('Unknown Node method ' + method);
    }
    return value;
  }
  function hop() {
    const direction = identifier();
    if (direction !== 'incoming' && direction !== 'outgoing') fail('Expected incoming or outgoing');
    take('(');
    const variable = string();
    take(',');
    const link = (direction === 'incoming' ? incoming : outgoing)(variable, vertex());
    take(')');
    if (peek() !== '.') return link;
    take('.'); take('with_type');
    return link.with_type(argument());
  }
  function field() {
    take('gql_col'); take('(');
    const variable = string();
    take(',');
    const field = string();
    take(')');
    return gql_col(variable, field);
  }
  function projection() {
    const column = field();
    take('.');
    const count = peek() === 'count';
    if (count) { take('count'); take('('); take(')'); take('.'); }
    take('alias');
    return (count ? column.count() : column).alias(argument());
  }
  function sortKey() {
    const direction = identifier();
    if (direction !== 'asc' && direction !== 'desc') return fail('Use asc or desc for an order key');
    take('(');
    const key = peek() === 'gql_col' ? field() : string();
    take(')');
    return (direction === 'asc' ? asc : desc)(key);
  }
  function comparison() {
    const left = field();
    take('.');
    const op = identifier();
    if (op !== 'eq' && op !== 'ne' && op !== 'lt' && op !== 'le' && op !== 'gt' && op !== 'ge') {
      return fail('Unknown comparison ' + op);
    }
    take('(');
    const right = peek() === 'gql_col' ? field() : scalar();
    take(')');
    return left[op](right);
  }

  const results = new Map<string, Program>();
  while (peek()) {
    const declaration = peek() === 'const';
    if (declaration) take('const');
    const key = declaration ? identifier() : '';
    if (tables.has(key) || graphs.has(key) || paths.has(key) || results.has(key)) fail('Duplicate binding ' + key);
    if (declaration) take('=');
    const fn = identifier();
    take('(');
    let result: Program | undefined;
    if (fn === 'gql_return' || fn === 'gql_return_distinct') {
      const graph = read(graphs, 'graph');
      take(',');
      const path = read(paths, 'path');
      take(',');
      const fields = list(')', projection);
      result = (fn === 'gql_return' ? gql_return : gql_return_distinct)(graph, path, ...fields);
    } else if (fn === 'order_by' || fn === 'limit') {
      const input = read(results, 'result');
      take(',');
      if (fn === 'order_by') result = order_by(input, ...list(')', sortKey));
      else {
        const count = scalar();
        if (typeof count !== 'number') return fail('Expected a numeric limit');
        take(')');
        result = limit(input, count);
      }
    }
    if (result) {
      if (peek() === ';') take(';');
      if (!peek()) return result;
      if (!declaration) fail('Name the result before applying order_by or limit');
      results.set(key, result);
      continue;
    }
    if (!declaration) fail('Use const to name a table, graph or path');
    switch (fn) {
      case 'tbl_def': tables.set(key, table()); break;
      case 'knowledge_graph': {
        const nodes = read(tables, 'Node table');
        let links;
        if (peek() === ',') { take(','); if (peek() !== ')') links = read(tables, 'Link table'); }
        graphs.set(key, knowledge_graph(nodes, links));
        break;
      }
      case 'matching': {
        const start = vertex();
        let hops;
        if (peek() === ',') { take(','); take('['); hops = list(']', hop); }
        paths.set(key, matching(start, hops));
        break;
      }
      case 'gql_where': {
        const input = read(paths, 'path');
        take(',');
        const conditions = [comparison()];
        while (peek() === ',') {
          take(',');
          if (peek() === ')') break;
          conditions.push(comparison());
        }
        paths.set(key, gql_where(input, ...conditions));
        break;
      }
      default: fail('Unknown BF function ' + fn);
    }
    if (peek() === ',') take(',');
    take(')');
    if (peek() === ';') take(';');
  }
  return fail('Finish the script with a projection, order_by or limit');
}

// Render the executable program as BF source. This is a canonical form, so a
// caller editing handwritten source should keep the original available for undo.
export function formatScript(program: Program): string {
  const { nodes, links, path, returns, distinct, orderBy, limit } = program;
  const quote = (value: unknown) => JSON.stringify(value);
  function table(name: string, columns: Program['nodes']) {
    return 'const ' + name + ' = tbl_def({\n' +
      columns.map(c => '  ' + c.name + ': ' + c.dtype + '([' + c.values.map(quote).join(', ') + ']),').join('\n') + '\n});';
  }
  function vertex(n: Program['path']['start']) {
    return 'node(' + quote(n.variable) + ')' + (n.label ? '.with_label(' + quote(n.label) + ')' : '') +
      (n.identity ? '.with_identity(' + quote(n.identity) + ')' : '') +
      (n.properties ?? []).map(p => '.with_property(' + quote(p.name) + ', ' + quote(p.value) + ')').join('');
  }
  function field(f: { variable: string; property: string }) {
    return 'gql_col(' + quote(f.variable) + ', ' + quote(f.property) + ')';
  }
  const lines = [table('nodes', nodes)];
  if (links.length) lines.push(table('links', links));
  lines.push('const graph = knowledge_graph(' + (links.length ? 'nodes, links' : 'nodes') + ');');
  const hops = path.links.map(h => '  ' + h.direction + '(' + quote(h.variable) + ', ' + vertex(h.target) + ')' +
    (h.kind ? '\n    .with_type(' + quote(h.kind) + ')' : '') + ',');
  lines.push('const path = matching(' + vertex(path.start) + (hops.length ? ', [\n' + hops.join('\n') + '\n]' : '') + ');');
  if (path.where?.length) {
    const methods = { '=': 'eq', '<>': 'ne', '<': 'lt', '<=': 'le', '>': 'gt', '>=': 'ge' };
    lines.push('const filtered = gql_where(path,',
      ...path.where.map(({ left, op, right }) => '  ' + field(left) + '.' + methods[op] + '(' +
        (right !== null && typeof right === 'object' ? field(right) : quote(right)) + '),'), ');');
  }
  lines.push('const result = ' + (distinct ? 'gql_return_distinct' : 'gql_return') +
    '(graph, ' + (path.where?.length ? 'filtered' : 'path') + ',',
    ...returns.map(p => '  ' + field(p) + (p.aggregate ? '.count()' : '') + '.alias(' + quote(p.alias) + '),'), ');');
  if (orderBy) {
    const keys = orderBy.map(({ key, descending }) => (descending ? 'desc' : 'asc') +
      '(' + (typeof key === 'string' ? quote(key) : field(key)) + ')');
    lines.push('const ordered = order_by(result, ' + keys.join(', ') + ');');
  }
  if (limit !== undefined) lines.push('limit(' + (orderBy ? 'ordered' : 'result') + ', ' + limit + ');');
  return lines.join('\n');
}
