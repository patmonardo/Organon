// Local replay of a proposed editorial review. No external actions or approvals.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { readProjection } from './projection';
import { inquiry, reviewMethod } from './inquiry';

async function exercise() {
  const study = inquiry(readProjection(fileURLToPath(new URL('../../../../../../', import.meta.url))));
  const { view, first, second } = await reviewMethod(study, 'attribute', 'craving', 'formations');
  assert.deepEqual(first.output, study.candidates);
  assert.deepEqual(second.output, study.named);
  assert(study.candidates.includes('craving → formations'));
  assert(study.named.includes('ignorance → formations'));
  assert(!study.named.includes('craving → formations'));
  console.log({ candidates: study.candidates.length, named: study.named.length, judgment: view.claim });
}

exercise().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
