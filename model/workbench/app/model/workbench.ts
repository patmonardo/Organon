import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { z } from 'zod';
import { gqlOperator } from '@organon/model/sdsl/analytics-gql';
import recording from '@data/algorithm-examples.json';
import { names, links } from '@data/referrals';
import { sampleName } from '@data/schema/algorithms';
import { catalog } from './doctrine-catalog';
import { gqlLesson } from './gql-lesson';
import { contactReferrals, type ContactReferrals } from './forms';
import { shellManual } from './shell-manual';

export const workbenchDesign = {
  id: 'workbench',
  title: 'Workbench',
  description: 'Follow a Program from its declaration to the evidence an Agent can use.',
  components: ['SessionStatus', 'ReturnStudy', 'Explore', 'MetaFrameStudies', 'GraphStudy', 'BusinessDemo'],
};

// Project only the recorded scores and query evidence the Workbench displays.
const rank = z.object({
  graphName: z.literal(sampleName), algorithm: z.literal('pagerank'), mode: z.literal('stream'),
  result: z.object({
    scores: z.array(z.number().nonnegative()).length(names.length),
    ranIterations: z.number().int().positive(), didConverge: z.boolean(),
  }),
}).parse(recording.direct).result;

const matches = gqlLesson.receipt.result;
if (gqlLesson.preview.task?.graphName !== sampleName || matches.column !== 'b.id' ||
    matches.truncated || matches.rowCount !== links.length) {
  throw new Error('Expected the complete contact referral query.');
}
const contacts = names.map((name, id) => {
  const sources = links.filter(([, to]) => to === id).map(([from]) => from);
  const received = matches.values.filter(value => value === String(id)).length;
  if (received !== sources.length) {
    throw new Error('Refresh the referral recording before comparing its results.');
  }
  return { name, sources, received, score: rank.scores[id] };
});

// Keep the recorded job outcome separate from the Form's judgment about its return.
function returnTrace(which: keyof ContactReferrals) {
  const { preview, form, scores } = contactReferrals[which];
  const published = which === 'published';
  const job = form.task_job_receipt;
  const report = form.run_report;
  const judgment = report.returnJudgment;
  const call = preview.task?.gdsl.components?.[0];
  if (!job || !judgment || !call || call.component !== 'pagerank' ||
      call.mode !== 'mutate' || job.state !== 'succeeded' || !judgment.executionSucceeded ||
      (published ? !job.persistedGraph || !scores || judgment.satisfied ||
        !judgment.missingEvidenceKinds.includes('dataset_artifact') || report.terminalDisposition !== 'return_contract_failed'
        : job.persistedGraph || !judgment.satisfied || report.terminalDisposition !== 'succeeded')) {
    throw new Error('Review the ' + which + ' PageRank recording against the return study.');
  }
  return {
    patterns: form.contract.form.morph.patterns, mode: call.mode,
    requested: preview.task?.outputGraphName, job, judgment,
  };
}

const [question, introduction] = readFileSync(
  join(process.cwd(), '../../gds/Doctrine/REFERENCES/form/return-judgment.md'), 'utf8',
).trim().split(/\r?\n\s*\r?\n/);

export const workbench = {
  study: {
    question: question.replace(/^# /, ''), introduction,
    published: returnTrace('published'),
    ephemeral: returnTrace('ephemeral'),
  },
  reading: gqlLesson.reading,
  graph: {
    name: sampleName, contacts, linkCount: links.length,
    query: { operator: gqlOperator, text: gqlLesson.query },
    pageRank: { iterations: rank.ranIterations, converged: rank.didConverge },
  },
  catalog: {
    examples: catalog.length, lessons: catalog.filter(row => row.exemplar).length,
    components: shellManual.components.length, guides: shellManual.guides.length,
  },
};
export type Workbench = typeof workbench;
