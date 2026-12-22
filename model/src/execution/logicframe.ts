import { GdsCollectionsOperations } from '@organon/logic';
import type { Program, Result } from '../sdsl/logicframe';
import { directCollect } from './direct-collect';

function verify({ documents, threshold, formulas }: Program, { rows, claims }: Result) {
  const domain = new Map(documents.map((text, i) => ['doc/' + i, text]));
  for (const { id, text, length, long } of rows) {
    if (domain.get(id) !== text || length !== Array.from(text).length || long !== (length > threshold)) {
      throw new Error('LogicFrame evidence disagrees with the document Feature');
    }
    domain.delete(id);
  }
  if (domain.size) throw new Error('Incomplete LogicFrame domain');
  const witnesses = rows.filter(row => row.long).length;
  if (claims.length !== formulas.length || claims.some(({ formula, truth }, i) =>
    formula !== formulas[i] || truth !== (formula === 'all x.Long(x)' ? witnesses === rows.length : witnesses > 0))) {
    throw new Error('LogicFrame claim disagrees with its witnesses');
  }
}

export const collect = directCollect(GdsCollectionsOperations.logicframe, verify);
