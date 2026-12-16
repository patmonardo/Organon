import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { doctrineCollection } from '@model/doctrine-catalog';
import { testVerb } from '@data/schema/doctrine';

const { entries, current, recorded, featured, language } = doctrineCollection();

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const ids = params.getAll('example');
  const entry = entries.find(row => row.example === ids[0]);
  if (ids.length && (ids.length !== 1 || !entry)) {
    return Response.json({ error: 'Unknown Doctrine example.' }, { status: 404 });
  }
  const selected = entry && {
    example: entry.example, question: entry.question, principle: entry.lesson?.principle,
    fixture: entry.fixture, lesson: entry.lesson?.path, batches: entry.batches,
  };
  if (params.has('sentence') || params.has('verb')) {
    const sentences = params.getAll('sentence');
    const verbs = params.getAll('verb');
    const reading = entry?.example === language.example && sentences.length === 1 && verbs.length === 1
      ? testVerb(language.study, sentences[0], verbs[0]) : undefined;
    if (!reading) return Response.json({ error: 'Unknown sentence or verb.' }, { status: 400 });
    const { sentence, subject, candidate } = reading;
    const links = [
      { id: sentence.subjectLink, kind: 'SUBJECT', source: sentence.id, target: subject.id },
      { id: candidate.link, kind: 'ACTION', source: subject.id, target: candidate.id },
      { id: sentence.verbLink, kind: 'VERB', source: sentence.id, target: sentence.verbId },
    ];
    const context = contextFromFactTrace(links.map(link => ({
      kind: 'baseframe.Link', payload: link,
      meta: { factStore: { store: 'Doctrine', op: 'index', ids: [link.id] } },
    })), { schema: { id: 'doctrine.sentence', name: 'Sentence scope' } });
    return Response.json({ source: 'recording', selected, reading, context });
  }
  const context = contextFromFactTrace(entries.map(({ example, topic, question, exemplar, fixture, sourceIndex }) => ({
    kind: 'doctrine.Example',
    payload: { example, topic, question, exemplar, fixture, sourceIndex },
    meta: { factStore: { store: 'Doctrine', op: 'index', ids: [example] } },
  })), { schema: { id: 'doctrine.baseframe', name: 'BaseFrame collection' }, maxFacts: entries.length });
  return Response.json({ context, recorded, current, selected, featured });
}
