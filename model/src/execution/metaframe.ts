import { directCollect } from './direct-collect';
import { Collect, type Program, type Result, inspect, schemaOf } from '../sdsl/metaframe';

function verify(program: Program, result: Result) {
  inspect(program, result);
  const { table, images } = result;
  const { select_where } = program.plan;
  const requested = program.plan.image?.predicates ?? [];
  if ((images?.length ?? 0) !== requested.length ||
    images?.some((image, i) => image.predicate !== requested[i])) {
    throw new Error('MetaFrame images differ from the Plan');
  }
  if (program.plan.image && images) {
    const { input, output, relation } = program.plan.image;
    const keys = table.rows.map(row => row[input]);
    if ((!relation && new Set(keys).size !== keys.length) || table.rows.some(row =>
      typeof row[input] !== 'string' || typeof row[output] !== 'string')) {
      throw new Error('Expected one text assignment per input key');
    }
    for (const { predicate, values, preimage } of images) {
      if (relation) {
        const judgments = new Map(table.rows.map(row => [row[input], row[predicate]]));
        if (table.rows.some(row => judgments.get(row[input]) !== row[predicate])) {
          throw new Error('Inconsistent source predicate ' + predicate);
        }
      }
      const matches = new Set(table.rows.filter(row => row[predicate] === true).map(row => row[output]));
      const witnesses = new Set(table.rows.filter(row => matches.has(row[output])).map(row => row[input]));
      if (table.rows.some(row => typeof row[predicate] !== 'boolean') ||
        matches.size !== values.length || new Set(values).size !== values.length || values.some(v => !matches.has(v)) ||
        witnesses.size !== preimage.length || new Set(preimage).size !== preimage.length || preimage.some(k => !witnesses.has(k))) {
        throw new Error('Incorrect image or preimage for ' + predicate);
      }
    }
  }
  const fields = schemaOf(program);
  const count = program.columns[0].values.length;
  if (fields.length !== table.columns.length || table.rows.length > count || (!select_where && table.rows.length !== count)
    || fields.some((f, i) => f.name !== table.columns[i].name || f.dtype !== table.columns[i].dtype)) {
    throw new Error('MetaFrame appearance differs from the Plan');
  }
}

export const collect = directCollect(Collect, verify);
export { collect as collectMetaFrame };
