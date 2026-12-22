import { Edge, Program } from '@organon/logic/dist/schema/graphframe-collect.js';
import { frameScript } from './frame-script';

export * from '@organon/logic/dist/schema/graphframe-collect.js';
export { Script } from './frame-script';

export function edge(source: number, target: number, type: string) {
  return Edge.parse({ source, target, type });
}

export function graph_frame(nodes: number[], relationships: Program['snapshot']['relationships']) {
  return {
    stream_relationships(relationshipTypes: string[] = []) {
      return Program.parse({ snapshot: { nodes, relationships }, relationshipTypes });
    },
  };
}

export const initialScript = `const result = graph_frame(
  [10, 20, 30, 40, 50],
  [
    edge(10, 20, "CITES"),
    edge(20, 30, "CITES"),
    edge(30, 10, "CITES"),
    edge(30, 40, "EXTENDS"),
    edge(40, 50, "EXTENDS"),
    edge(50, 10, "CITES"),
  ],
).stream_relationships(["CITES"]);`;

export function parseScript(text: string) {
  const { peek, take, identifier, list, scalar, fail } = frameScript(text);
  if (peek() === 'const') { take(); identifier(); take('='); }
  take('graph_frame'); take('('); take('[');
  const nodes = list(']', scalar);
  take(','); take('[');
  const relationships = list(']', () => {
    take('edge'); take('(');
    const source = scalar(); take(',');
    const target = scalar(); take(',');
    const type = scalar(); take(')');
    return { source, target, type };
  });
  if (peek() === ',') take();
  take(')'); take('.'); take('stream_relationships'); take('(');
  let relationshipTypes: unknown[] = [];
  if (peek() === '[') {
    take('[');
    relationshipTypes = list(']', scalar);
  }
  take(')');
  if (peek() === ';') take();
  if (peek()) fail('Unexpected statement after stream_relationships');
  return Program.parse({ snapshot: { nodes, relationships }, relationshipTypes });
}
