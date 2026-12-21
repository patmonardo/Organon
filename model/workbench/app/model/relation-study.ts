import type { GraphicShape } from '../../../src/schema/graphic';

const vertices = ['A', 'B', 'C', 'D'];
const edges = [['A', 'B'], ['A', 'D'], ['B', 'C'], ['D', 'C']];

export function relationStudy(closed: boolean) {
  const relation = closed ? [...edges, ['A', 'C']] : edges;
  const has = (x: string, y: string) => relation.some(([a, b]) => x === a && y === b);
  const paths = relation.flatMap(([x, y]) =>
    relation.filter(([a]) => a === y).map(([, z]) => ({ x, y, z, satisfied: has(x, z) })));
  const failures = paths.filter(path => !path.satisfied);
  const series = vertices.map(label => ({ label, value: relation.filter(([x]) => x === label).length }));
  const graphics = [
    {
      type: 'mermaid', title: 'Directed relation',
      description: relation.map(([a, b]) => a + ' to ' + b).join(', '),
      source: ['flowchart LR', ...relation.map(([a, b]) => '  ' + a + '(( ' + a + ' )) --> ' + b + '(( ' + b + ' ))')].join('\n'),
    },
    { type: 'chart', title: 'Outgoing edges', series },
    {
      type: 'math', title: 'Transitivity',
      tex: String.raw`\forall x\, y\, z.\quad R\,x\,y \land R\,y\,z \Rightarrow R\,x\,z`,
      hol: String.raw`!x y z. R x y /\ R y z ==> R x z`,
    },
  ] as const satisfies readonly GraphicShape[];
  return { closed, graphics, paths, failures };
}
