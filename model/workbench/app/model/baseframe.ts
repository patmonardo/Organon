import { BaseFrameStudies } from '@data/schema/baseframe';
import { doctrineReading } from './doctrine';

// Both views read the same lesson and validated recording. The notation is
// teaching material, separate from the Polars plans captured by Rust.
export const reading = doctrineReading('baseframe');
const queries = reading.lesson?.queries;
if (queries?.length !== 2 || !queries[0].includes('HAS_LEMMA') || !queries[1].includes('count(t.word)')) {
  throw new Error('Exemplar 034 requires the Token walk and unigram GQL readings.');
}
export const notation = { walks: queries[0], surprisal: queries[1] };
export const studies = BaseFrameStudies.parse(JSON.parse(reading.evidence));
