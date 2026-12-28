import { Collect, schemaOf, type Program, type Result } from '../sdsl/dataframe';
import { directCollect } from './direct-collect';

export function verify(input: Program, output: Result) {
  const schema = schemaOf(input);
  if (output.rows.length > input.columns[0].values.length || schema.length !== output.columns.length ||
      schema.some(({ name, dtype }, i) => name !== output.columns[i].name || dtype !== output.columns[i].dtype)) {
    throw new Error('Collected DataFrame differs from the declared projection');
  }
}

export const collect = directCollect(Collect, verify);
export { collect as collectFrame };
