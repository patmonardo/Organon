import { frameScript } from '../frame-script';
import { gql_col, gql_return, incoming, matching, node, outgoing, type Program } from './functions';

// Read BaseFrame's MATCH / RETURN notation over the supplied inline graph.
// The graph stays with the caller. Only the pattern and projections come from text.
export function parseGql(text: string, graph: Pick<Program, 'nodes' | 'links'>): Program {
  const { peek, take, identifier, scalar, fail } = frameScript(text);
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
      take('id');
      take(':');
      if (!/^["']/.test(peek() ?? '')) return fail('Expected a quoted Node id');
      const id = scalar();
      if (typeof id !== 'string' || !id) return fail('Expected a nonempty Node id');
      pattern = pattern.with_identity(id);
      take('}');
    }
    take(')');
    return pattern;
  }

  if (!accept('MATCH')) fail('Start with MATCH (n)');
  const start = vertex();
  const links = [];
  while (peek() === '-' || peek() === '<') {
    if (links.length === 2) fail('BaseFrame accepts up to two hops');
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
  if (!accept('RETURN')) fail('Expected RETURN after the path');
  const projections = [];
  do {
    const variable = identifier();
    const field = accept('.') ? identifier() : undefined;
    // A bare binding projects its id, since BaseFrame returns scalar columns.
    const alias = accept('AS') ? identifier() : field ? variable + '_' + field : variable;
    projections.push(gql_col(variable, field ?? 'id').alias(alias));
  } while (accept(','));
  accept(';');
  if (peek()) fail('Expected the end of the query');

  // Give anonymous Links a binding for the path inspector. Never capture a
  // user variable (including an otherwise unbound name in RETURN).
  const path = matching(start, links);
  const used = new Set([path.start.variable, ...path.links.flatMap(h => [h.variable, h.target.variable]),
    ...projections.map(p => p.variable)]);
  let index = 0;
  for (const link of path.links) {
    if (!link.variable) {
      do { link.variable = 'edge' + ++index; } while (used.has(link.variable));
    }
  }
  return gql_return({ nodes: graph.nodes, links: graph.links }, path, ...projections);
}
