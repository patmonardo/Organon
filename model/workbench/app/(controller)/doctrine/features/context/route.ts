import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { featureCase, featureRow } from '@data/schema/feature-study';
import { exercise, fixture, lesson, study } from '@model/feature-study';

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const [key = 'double', ...extra] = params.getAll('conflict');
  const [input = '2', ...duplicates] = params.getAll('input');
  const selected = featureCase(study, key);
  const index = selected?.columns[0].values.findIndex(value => String(value) === input) ?? -1;
  if (!selected || index < 0 || extra.length || duplicates.length) {
    return Response.json({ error: 'Unknown Feature comparison or input.' }, { status: 400 });
  }
  const row = featureRow(selected, index);
  const { cases, ...graph } = study;
  const context = contextFromFactTrace(study.order.map(feature => ({
    kind: 'metaframe.Feature',
    payload: {
      feature, providers: study.links.filter(l => l.feature === feature),
      refusal: selected.refusals.find(r => r.feature === feature) ?? null,
      input: row.value, value: row[feature],
    },
    meta: { factStore: { store: 'Doctrine', op: 'index', ids: [key + '/' + input + '/' + feature] } },
  })), { schema: { id: 'doctrine.features', name: 'Feature dependencies' } });
  return Response.json({
    source: 'recording', fixture, exercise, principle: lesson.principle, graph, selected, row, context,
    comparisons: cases.map(c => c.conflict ?? 'none'),
  });
}
