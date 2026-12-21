import type { GraphicShape } from '../../schema/graphic';
import type { RelationComponent } from '../../sdsl/idea';

export function evaluateRelation({ edges, candidate }: RelationComponent, selected: boolean) {
  const vertices = [...new Set([...edges.flat(), ...candidate])].sort();
  const relation = selected ? [...edges, candidate] : edges;
  const has = (x: string, y: string) => relation.some(([a, b]) => x === a && y === b);
  const paths = relation.flatMap(([x, y]) =>
    relation.filter(([a]) => a === y).map(([, z]) => ({ x, y, z, satisfied: has(x, z) })));
  const failures = paths.filter(path => !path.satisfied);
  const series = vertices.map(label => ({ label, value: relation.filter(([x]) => x === label).length }));
  const graphics = {
    diagram: {
      type: 'mermaid', title: 'Directed relation',
      description: relation.map(([a, b]) => a + ' to ' + b).join(', '),
      source: ['flowchart LR', ...vertices.map(v => '  ' + v + '(( ' + v + ' ))'), ...relation.map(([a, b]) => '  ' + a + ' --> ' + b)].join('\n'),
    },
    counts: { type: 'chart', title: 'Outgoing edges', series },
    rule: {
      type: 'math', title: 'Transitivity',
      tex: String.raw`\forall x\, y\, z.\quad R\,x\,y \land R\,y\,z \Rightarrow R\,x\,z`,
      hol: String.raw`!x y z. R x y /\ R y z ==> R x z`,
    },
  } satisfies Record<string, GraphicShape>;
  return { selected, candidate, vertices, relation, graphics, paths, failures };
}

export type RelationStudy = ReturnType<typeof evaluateRelation>;
