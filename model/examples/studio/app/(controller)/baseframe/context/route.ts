import { contextFromFactTrace } from '@sdk/sdsl/fact-trace';
import { notation, selection, studies } from '@/model/baseframe';

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const selected = selection(params.get('study') ?? 'walks', params.get('row') ?? '0');
  if (!selected) return Response.json({ error: 'Unknown BaseFrame study or result row.' }, { status: 400 });

  const { study, index } = selected;
  const frame = studies[study];
  const context = contextFromFactTrace([{
    kind: 'baseframe.Observation',
    payload: frame,
    meta: { factStore: { store: 'BaseFrame', op: 'index', kind: study, ids: [frame.plan.result] } },
  }], { schema: { id: 'baseframe.study', name: 'BaseFrame study' } });
  return Response.json({ source: 'recording', exemplar: '034', study, notation: notation[study], selectedRow: index, context });
}
