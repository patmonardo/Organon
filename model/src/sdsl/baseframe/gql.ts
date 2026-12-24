import { frameScript } from '../frame-script';
import {
  asc, ComparisonOp, desc, gql_col, gql_return, gql_return_distinct, gql_where, incoming,
  limit, matching, maxInlineHops, node, order_by, outgoing, type Program, type Projection, type SortKey,
} from './functions';

// Read BaseFrame's MATCH / WHERE / WITH / RETURN notation over the supplied inline graph.
// The graph stays with the caller. Only the query comes from text.
export function parseGql(text: string, graph: Pick<Program, 'nodes' | 'links'>): Program {
  const { peek, take, identifier, scalar, fail } = frameScript(text);
  const referenced = new Set<string>();
  function field() {
    const variable = identifier();
    referenced.add(variable);
    take('.');
    return gql_col(variable, identifier());
  }
  function comparison() {
    const left = field();
    let symbol = take();
    if ((symbol === '<' || symbol === '>') && peek() === '=') symbol += take();
    else if (symbol === '<' && peek() === '>') symbol += take();
    const op = ComparisonOp.safeParse(symbol);
    if (!op.success) return fail('Expected =, <>, <, <=, > or >= in WHERE');
    const right = peek(1) === '.' ? field() : scalar();
    return left.compare(op.data, right);
  }
  function accept(token: string) {
    if (peek()?.toUpperCase() !== token) return false;
    take();
    return true;
  }
  function vertex() {
    take('(');
    let pattern = node(identifier());
    if (accept(':')) pattern = pattern.with_label(identifier());
    if (accept('{')) {
      do {
        const key = identifier();
        take(':');
        const value = scalar();
        if (key === 'id') {
          if (pattern.pattern.identity !== undefined) return fail('Duplicate Node id');
          if (typeof value !== 'string' || !value) return fail('Expected a nonempty Node id');
          pattern = pattern.with_identity(value);
        } else pattern = pattern.with_property(key, value);
      } while (accept(','));
      take('}');
    }
    take(')');
    return pattern;
  }

  if (!accept('MATCH')) fail('Start with MATCH (n)');
  const start = vertex();
  const links = [];
  while (peek() === '-' || peek() === '<') {
    if (links.length === maxInlineHops) fail('Inline BaseFrame accepts up to ' + maxInlineHops + ' hops');
    const reverse = accept('<');
    take('-');
    take('[');
    const variable = peek() === ':' || peek() === ']' ? undefined : identifier();
    const kind = accept(':') ? identifier() : undefined;
    take(']');
    take('-');
    if (!reverse) take('>');
    const hop = (reverse ? incoming : outgoing)(variable ?? '', vertex());
    links.push(kind ? hop.with_type(kind) : hop);
  }
  let path = matching(start, links);
  if (accept('WHERE')) {
    const conditions = [comparison()];
    while (accept('AND')) conditions.push(comparison());
    path = gql_where(path, ...conditions);
  }
  // One grouped scope. Returning every alias keeps the grouping keys
  // visible to the caller and lets the wire carry a single projection.
  const scope = new Map<string, Projection>();
  if (accept('WITH')) {
    do {
      const count = peek(1) === '(' && accept('COUNT');
      if (count) take('(');
      const input = field();
      if (count) take(')');
      if (!accept('AS')) fail('Name each WITH column using AS');
      const alias = identifier();
      if (scope.has(alias)) fail('Duplicate WITH alias ' + alias);
      scope.set(alias, (count ? input.count() : input).alias(alias));
    } while (accept(','));
    if (![...scope.values()].some(p => p.aggregate)) fail('Grouped WITH requires COUNT(property)');
  }
  if (!accept('RETURN')) fail('Expected RETURN after MATCH, WHERE or WITH');
  const distinct = !scope.size && peek(1) !== '.' && accept('DISTINCT');
  const projections: Projection[] = [];
  if (scope.size) {
    do {
      const alias = identifier();
      const item = scope.get(alias);
      if (!item || peek() === '.') return fail('Expected an unused WITH alias in RETURN');
      projections.push(item);
      scope.delete(alias);
    } while (accept(','));
    if (scope.size) fail('RETURN must include every WITH alias');
  } else {
    do {
      const variable = identifier();
      const field = accept('.') ? identifier() : undefined;
      // A bare binding projects its id, since BaseFrame returns scalar columns.
      const alias = accept('AS') ? identifier() : field ? variable + '_' + field : variable;
      projections.push(gql_col(variable, field ?? 'id').alias(alias));
    } while (accept(','));
  }
  const order: SortKey[] = [];
  if (accept('ORDER')) {
    if (!accept('BY')) fail('Expected BY after ORDER');
    do {
      const key = peek(1) === '.' ? field() : identifier();
      const descending = accept('DESC');
      if (!descending) accept('ASC');
      order.push(descending ? desc(key) : asc(key));
    } while (accept(','));
  }
  let count: number | undefined;
  if (accept('LIMIT')) {
    if (!/^\d+$/.test(peek() ?? '')) fail('Expected a nonnegative integer after LIMIT');
    count = Number(take());
  }
  accept(';');
  if (peek()) fail('Expected the end of the query');

  // Give anonymous Links a binding for the path inspector. Never capture a
  // user variable (including an unbound name in WHERE, RETURN or ORDER BY).
  const used = new Set([...referenced, path.start.variable, ...path.links.flatMap(h => [h.variable, h.target.variable]),
    ...projections.map(p => p.variable)]);
  let index = 0;
  for (const link of path.links) {
    if (!link.variable) {
      do { link.variable = 'edge' + ++index; } while (used.has(link.variable));
    }
  }
  let query = (distinct ? gql_return_distinct : gql_return)({ nodes: graph.nodes, links: graph.links }, path, ...projections);
  if (order.length) query = order_by(query, ...order);
  return count === undefined ? query : limit(query, count);
}
