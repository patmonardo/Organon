import type { Cell, Program as Frame } from '../dataframe/schema';
import { Program, type Comparison, type Node, type Hop, type Projection, type Path, type SortKey } from '@organon/logic/dist/schema/baseframe.js';

export * from '@organon/logic/dist/schema/baseframe.js';
export { tbl_def, i64, f64, str, bool } from '../dataframe/functions';

export function knowledge_graph(nodes: Frame, links?: Frame) {
  if (nodes.steps.length || links?.steps.length) throw new Error('Use inline source tables for a KnowledgeGraph');
  return { nodes: nodes.columns, links: links?.columns ?? [] };
}

class NodePattern {
  constructor(readonly pattern: Node) {}
  with_label(label: string) { return new NodePattern({ ...this.pattern, label }); }
  with_identity(identity: string) { return new NodePattern({ ...this.pattern, identity }); }
  with_property(name: string, value: Cell) {
    return new NodePattern({ ...this.pattern, properties: [...(this.pattern.properties ?? []), { name, value }] });
  }
}
class LinkPattern {
  constructor(readonly pattern: Hop) {}
  with_type(kind: string) { return new LinkPattern({ ...this.pattern, kind }); }
}

export function node(variable: string) { return new NodePattern({ variable }); }
export function outgoing(variable: string, target: NodePattern) {
  return new LinkPattern({ variable, direction: 'outgoing', target: target.pattern });
}
export function incoming(variable: string, target: NodePattern) {
  return new LinkPattern({ variable, direction: 'incoming', target: target.pattern });
}
export function matching(start: NodePattern, links: LinkPattern[] = []): Path {
  return { start: start.pattern, links: links.map(link => link.pattern) };
}
type Operand = GraphColumn | Cell;
class GraphColumn {
  constructor(readonly field: Comparison['left']) {}
  alias(alias: string): Projection { return { ...this.field, alias }; }
  count() {
    return { alias: (alias: string): Projection => ({ ...this.field, alias, aggregate: 'count' }) };
  }
  compare(op: Comparison['op'], rhs: Operand): Comparison {
    return { left: this.field, op, right: rhs instanceof GraphColumn ? rhs.field : rhs };
  }
  eq(rhs: Operand) { return this.compare('=', rhs); }
  ne(rhs: Operand) { return this.compare('<>', rhs); }
  lt(rhs: Operand) { return this.compare('<', rhs); }
  le(rhs: Operand) { return this.compare('<=', rhs); }
  gt(rhs: Operand) { return this.compare('>', rhs); }
  ge(rhs: Operand) { return this.compare('>=', rhs); }
}
export function gql_col(variable: string, property: string) {
  return new GraphColumn({ variable, property });
}
export function gql_where(path: Path, ...conditions: Comparison[]): Path {
  if (!conditions.length) throw new Error('Expected a WHERE comparison');
  return { ...path, where: [...(path.where ?? []), ...conditions] };
}
export function gql_return(graph: ReturnType<typeof knowledge_graph>, path: Path, ...returns: Projection[]): Program {
  return Program.parse({ ...graph, path, returns });
}
export function gql_return_distinct(graph: ReturnType<typeof knowledge_graph>, path: Path, ...returns: Projection[]): Program {
  return Program.parse({ ...graph, path, returns, distinct: true });
}
export function asc(key: string | GraphColumn): SortKey {
  return { key: typeof key === 'string' ? key : key.field, descending: false };
}
export function desc(key: string | GraphColumn): SortKey {
  return { ...asc(key), descending: true };
}
export function order_by(input: Program, ...orderBy: SortKey[]): Program {
  if (input.orderBy || input.limit !== undefined) throw new Error('ORDER BY must follow RETURN and precede LIMIT');
  return Program.parse({ ...input, orderBy });
}
export function limit(input: Program, count: number): Program {
  if (input.limit !== undefined) throw new Error('Duplicate LIMIT');
  return Program.parse({ ...input, limit: count });
}

export function conditionText({ left, op, right }: Comparison) {
  const field = (f: Comparison['left']) => f.variable + '.' + f.property;
  return field(left) + ' ' + op + ' ' + (right !== null && typeof right === 'object' ? field(right) : JSON.stringify(right));
}

// A reading of the pattern, displayed alongside the executable TSJSON.
export function notation({ path, returns, distinct, orderBy, limit }: Program) {
  const vertex = ({ variable, label, identity, properties }: Node) => {
    const fields = (properties ?? []).map(({ name, value }) => name + ': ' + JSON.stringify(value));
    if (identity) fields.unshift('id: ' + JSON.stringify(identity));
    return '(' + variable + (label ? ':' + label : '') + (fields.length ? ' {' + fields.join(', ') + '}' : '') + ')';
  };
  const hops = path.links.map(({ direction, variable, kind, target }) => {
    const edge = '[' + variable + (kind ? ':' + kind : '') + ']';
    return (direction === 'outgoing' ? '-' + edge + '->' : '<-' + edge + '-') + vertex(target);
  });
  const where = path.where?.length ? '\nWHERE ' + path.where.map(conditionText).join(' AND ') : '';
  const order = orderBy?.map(({ key, descending }) =>
    (typeof key === 'string' ? key : key.variable + '.' + key.property) + (descending ? ' DESC' : ' ASC'));
  const projection = returns.map(p => {
    const input = p.variable + '.' + p.property;
    return (p.aggregate ? 'count(' + input + ')' : input) + ' AS ' + p.alias;
  }).join(',\n       ');
  const output = returns.some(p => p.aggregate)
    ? '\nWITH ' + projection + '\nRETURN ' + returns.map(p => p.alias).join(', ')
    : '\nRETURN ' + (distinct ? 'DISTINCT ' : '') + projection;
  return 'MATCH ' + vertex(path.start) + hops.join('') + where + output +
    (order ? '\nORDER BY ' + order.join(', ') : '') + (limit === undefined ? '' : '\nLIMIT ' + limit);
}
