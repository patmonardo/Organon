import { ComponentMoments, GdsComponentCollectors, componentCellOf, frameIdeaOf } from '@organon/logic';
import { directCollect } from './direct-collect';
import { verify } from './dataframe';

export function componentCollect(name: keyof typeof GdsComponentCollectors) {
  return directCollect(GdsComponentCollectors[name], (program, output) => {
    if (output.name !== name || output.frame !== frameIdeaOf(name)?.name) {
      throw new Error('Unexpected Component owner for ' + name);
    }
    const cell = componentCellOf(name);
    if (!cell || cell.coordinate !== output.coordinate ||
        cell.frameAxis.some((c, i) => c !== output.frameAxis[i]) ||
        cell.componentAxis.some((c, i) => c !== output.componentAxis[i])) {
      throw new Error('Unexpected Component coordinates');
    }
    const expected = program.moment ? [program.moment] : ComponentMoments;
    const selected = new Set(output.tables.map(t => t.name));
    if (output.moments.length !== expected.length || output.moments.some((m, i) =>
      m.name !== expected[i] || m.coordinate !== cell.coordinate + 'AUM'[ComponentMoments.indexOf(m.name)] ||
      new Set(m.tables).size !== m.tables.length || m.tables.some(t => !selected.has(t)) ||
      (program.moment && m.tables.length !== selected.size))) {
      throw new Error('Unexpected Component moment selection');
    }
    if ((program.table && output.tables.length !== 1) ||
        selected.size !== output.tables.length ||
        output.tables.some(t => (program.table && t.name !== program.table) ||
          (program.field && !t.columns.some(([field]) => field === program.field)))) {
      throw new Error('Unexpected Component table selection');
    }
    if (program.input && output.data) verify(program.input, output.data);
    else if (program.input || output.data) throw new Error('Unexpected Component data');
  });
}
