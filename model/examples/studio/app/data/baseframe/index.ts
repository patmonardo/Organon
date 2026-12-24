import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import recording from '@gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies } from '@/schema/baseframe';

// The GQL notation explains the experiment. Only the recording supplies its plans and results.
const exemplar = readFileSync(join(process.cwd(),
  '../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md'), 'utf8').replaceAll('\r\n', '\n');
const queries = Array.from(exemplar.matchAll(/^```gql\n([\s\S]*?)\n```$/gm), match => match[1]);
const principle = exemplar.match(/^## Principle\n+([\s\S]+?)\n\n/m)?.[1].replaceAll('**', '');
if (!principle || queries.length !== 2 || !queries[0].includes('HAS_LEMMA') || !queries[1].includes('count(t.word)')) {
  throw new Error('Expected the Token walk and unigram studies in Exemplar 034.');
}

const studies = BaseFrameStudies.parse(recording);
const notation = { walks: queries[0], surprisal: queries[1] };
export const lesson = { studies, notation, principle };
