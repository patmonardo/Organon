import type { Program as Frame } from '../dataframe/schema';
import { Program, type Node, type Hop, type Projection, type Path } from '@organon/logic/dist/schema/baseframe.js';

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
export function gql_col(variable: string, property: string) {
  return { alias: (alias: string): Projection => ({ variable, property, alias }) };
}
export function gql_return(graph: ReturnType<typeof knowledge_graph>, path: Path, ...returns: Projection[]): Program {
  return Program.parse({ ...graph, path, returns });
}

// A reading of the pattern, displayed alongside the executable TSJSON.
export function notation({ path, returns }: Program) {
  const vertex = ({ variable, label, identity }: Node) =>
    '(' + variable + (label ? ':' + label : '') + (identity ? ' {id: ' + JSON.stringify(identity) + '}' : '') + ')';
  const hops = path.links.map(({ direction, variable, kind, target }) => {
    const edge = '[' + variable + (kind ? ':' + kind : '') + ']';
    return (direction === 'outgoing' ? '-' + edge + '->' : '<-' + edge + '-') + vertex(target);
  });
  return 'MATCH ' + vertex(path.start) + hops.join('') + '\nRETURN ' +
    returns.map(p => p.variable + '.' + p.property + ' AS ' + p.alias).join(',\n       ');
}
