import { isDeepStrictEqual } from 'node:util';
import { z } from 'zod';
import { gqlComponent, GqlPreviewSchema, GqlReceiptSchema } from '@organon/model/sdsl/analytics-gql';
import { referrals } from '@data/referrals';
import { doctrineReading } from './doctrine';
import { shellManual } from './shell-manual';

const reading = doctrineReading('referrals');
const source = JSON.parse(reading.evidence);
const guide = shellManual.guides.find(guide => guide.id === 'gql');
if (guide?.calls[0].name !== gqlComponent || source.query !== guide.calls[0].settings.query || !isDeepStrictEqual(source.snapshot, referrals)) {
  throw new Error('Check the contact sample and refresh the GQL recording.');
}
const recording = z.object({
  query: z.string(), preview: GqlPreviewSchema, receipt: GqlReceiptSchema,
}).parse(source);

export const gqlLesson = { ...recording, reading };
