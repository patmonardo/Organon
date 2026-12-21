import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { documentReading } from '@data/schema/document-study';
import { chapters, documents, fixture, lesson } from '@model/document-study';

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const [sort = 'dog', ...extraSorts] = params.getAll('premise');
  const [id = '02-cat.txt', ...extraIds] = params.getAll('document');
  const selected = (sort === 'dog' || sort === 'cat') && documentReading(documents, sort, id);
  if (!selected || extraSorts.length || extraIds.length) {
    return Response.json({ error: 'Unknown document or premise.' }, { status: 400 });
  }
  const { document, feature, value, refusal, rule, result } = selected;
  const context = contextFromFactTrace([
    { kind: 'corpus.Document', payload: document,
      meta: { factStore: { store: 'Doctrine', op: 'index', ids: [id] } } },
    { kind: 'metaframe.Feature', payload: { id, feature, value, refusal },
      meta: { factStore: { store: 'Doctrine', op: 'index', ids: [feature + '/' + id] } } },
    { kind: 'logicframe.Subsort', payload: { id, rule, feature: 'is_mammal', value: result },
      meta: { factStore: { store: 'Doctrine', op: result === null ? 'index' : 'project', ids: [sort + '/' + id] } } },
  ], { schema: { id: 'doctrine.documents', name: 'Document judgments' } });
  return Response.json({
    source: 'recording', fixture, principle: lesson.principle, selected, context, chapters,
    domain: documents.documents, run: documents.runs[sort],
  });
}
