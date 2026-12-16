import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { doctrineCollection } from '@model/doctrine-catalog';

export function GET() {
  const { entries, current, recorded } = doctrineCollection();
  const context = contextFromFactTrace(entries.map(({ example, topic, question, exemplar, fixture, sourceIndex }) => ({
    kind: 'doctrine.Example',
    payload: { example, topic, question, exemplar, fixture, sourceIndex },
    meta: { factStore: { store: 'Doctrine', op: 'index', ids: [example] } },
  })), { schema: { id: 'doctrine.baseframe', name: 'BaseFrame collection' }, maxFacts: entries.length });
  return Response.json({ context, recorded, current });
}
