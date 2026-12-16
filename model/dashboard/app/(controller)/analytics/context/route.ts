import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { notation, studies } from '@model/baseframe';

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const study = params.get('study') ?? 'walks';
  const index = params.get('row') ?? '0';
  if ((study !== 'walks' && study !== 'surprisal') || !/^\d+$/.test(index) || !studies[study].rows[Number(index)]) {
    return Response.json({ error: 'Unknown BaseFrame study or result row.' }, { status: 400 });
  }
  const frame = studies[study];
  const context = contextFromFactTrace([{
    kind: 'baseframe.Observation',
    payload: frame,
    meta: { factStore: { store: 'BaseFrame', op: 'index', kind: study, ids: [frame.plan.result] } },
  }], { schema: { id: 'baseframe.study', name: 'BaseFrame study' } });
  return Response.json({ source: 'recording', exemplar: '034', study, notation: notation[study], selectedRow: Number(index), context });
}
