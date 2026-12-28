import { GdsComponentCollectors, frameIdeaOf } from '@organon/logic';
import { directCollect } from './direct-collect';
import { verify } from './dataframe';

export function componentCollect(name: keyof typeof GdsComponentCollectors) {
  return directCollect(GdsComponentCollectors[name], (program, output) => {
    if (output.name !== name || output.frame !== frameIdeaOf(name)?.name) {
      throw new Error('Unexpected Component owner for ' + name);
    }
    if ((program.table && output.tables.length !== 1) ||
        new Set(output.tables.map(t => t.name)).size !== output.tables.length ||
        output.tables.some(t => (program.table && t.name !== program.table) ||
          (program.field && !t.columns.some(([field]) => field === program.field)))) {
      throw new Error('Unexpected Component table selection');
    }
    if (program.input && output.data) verify(program.input, output.data);
    else if (program.input || output.data) throw new Error('Unexpected Component data');
  });
}
