import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { z } from 'zod';
import { ComponentPlanSchema } from '@organon/model/sdsl/task-snapshot';
import { compileRequest, type Catalog, type Step } from '@data/schema/algorithms';

const snapshot = z.object({ request: z.unknown(), gdsl: ComponentPlanSchema });
const evidence = z.object({ mutate: snapshot, stream: snapshot });

// Check both recorded requests against the same referral recipe that opens in
// Automation. Only the Kernel supplies the edges shown in the lesson.
export function referralStudy(root: string, steps: Step[]) {
  const reference = 'Doctrine/REFERENCES/shell/referral-plans.md';
  const fixture = 'fixtures.old/collections/shell/referral_plans.json';
  const text = readFileSync(join(root, reference), 'utf8').replaceAll('\r\n', '\n');
  const [title, principle] = text.split('\n\n');
  function paragraph(heading: string) {
    const body = text.split('## ' + heading + '\n\n')[1]?.split('\n\n')[0]?.trim();
    if (!body) throw new Error('Missing ' + heading + ' in ' + reference);
    return body;
  }
  const previews = evidence.parse(JSON.parse(readFileSync(join(root, fixture), 'utf8')));
  const [rank, wcc] = steps;
  if (steps.length !== 2 || rank.name !== 'pagerank' || rank.mode !== 'mutate' ||
      wcc.name !== 'wcc' || wcc.mode !== 'stream') {
    throw new Error('Review the PageRank and WCC calls in the referral guide.');
  }
  const catalog: Catalog = { graphs: [], algorithms: [
    { name: rank.name, modes: ['stream', rank.mode] },
    { name: wcc.name, modes: [wcc.mode] },
  ] };
  function studyCase(mode: 'mutate' | 'stream') {
    const settings = JSON.parse(rank.settings);
    if (mode === 'stream') delete settings.mutateProperty;
    const request = compileRequest({
      graph: null, action: 'preview', steps: [{ ...rank, mode, settings: JSON.stringify(settings) }, wcc],
    }, catalog);
    const preview = previews[mode];
    const calls = preview.gdsl.components;
    if (!isDeepStrictEqual(request, preview.request) ||
        calls?.length !== 2 || calls[0].component !== 'pagerank' || calls[0].index !== 0 ||
        calls[0].mode !== mode || calls[1].component !== 'wcc' || calls[1].mode !== 'stream' ||
        !isDeepStrictEqual(calls[1].requires, mode === 'mutate' ? [0] : [])) {
      throw new Error('Review the ' + mode + ' lesson against the Kernel previews in ' + fixture);
    }
    return { request, gdsl: preview.gdsl, requires: calls[1].requires, explanation: paragraph('PageRank in ' + mode + ' mode') };
  }
  return {
    title: title.replace(/^# /, ''), principle, exercise: paragraph('Try it'), reference, fixture,
    cases: { mutate: studyCase('mutate'), stream: studyCase('stream') },
  };
}
export type ReferralStudy = ReturnType<typeof referralStudy>;
