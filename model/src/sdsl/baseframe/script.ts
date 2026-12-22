import { frameScript } from '../frame-script';
import { gql_col, gql_return, incoming, knowledge_graph, matching, node, outgoing, type Program } from './functions';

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
      else fail('Unknown Node method ' + method);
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
  function projection() {
    take('gql_col'); take('(');
    const variable = string();
    take(',');
    const field = string();
    take(')'); take('.'); take('alias');
    return gql_col(variable, field).alias(argument());
  }

  while (peek()) {
    const declaration = peek() === 'const';
    if (declaration) take('const');
    const key = declaration ? identifier() : '';
    if (tables.has(key) || graphs.has(key) || paths.has(key)) fail('Duplicate binding ' + key);
    if (declaration) take('=');
    const fn = identifier();
    take('(');
    if (fn === 'gql_return') {
      const graph = read(graphs, 'graph');
      take(',');
      const path = read(paths, 'path');
      take(',');
      const fields = list(')', projection);
      if (peek() === ';') take(';');
      if (peek()) fail('Expected gql_return to be the final statement');
      return gql_return(graph, path, ...fields);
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
      default: fail('Unknown BF function ' + fn);
    }
    if (peek() === ',') take(',');
    take(')');
    if (peek() === ';') take(';');
  }
  return fail('Finish the script with gql_return');
}
