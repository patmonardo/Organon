// Run with pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/contact-referrals.ts
// Add --rest to target a running local Application Server with ORGANON_APP_TOKEN.
import assert from 'node:assert/strict';
import { writeFile } from 'node:fs/promises';
import { createAbsoluteFormClient } from '@absolute/core';
import { exampleSession, openKernelSession } from '../../logic/examples/src/gds/_tsjson';
import { previewForm } from '../src/sdsl/form-preview';
import { FormReflectionSchema } from '../src/sdsl/form-reflection';
import { TaskSnapshotSchema } from '../src/sdsl/task-snapshot';
import { connectApplicationServer } from './application-rest';
import { contact } from './dashboard/app/data/schema/contact';

// Only synthetic IDs and links cross into the graph. Keep the validated records local.
const contacts = ['Astra', 'Bea', 'Chen', 'Dara', 'Eli'].map(name =>
  contact.values.parse({ name, email: name + '@example.com' }));
const links = [[0, 1], [1, 2], [2, 0], [3, 0], [4, 0]];
const fields = contact.specification.features;
const graphName = 'contact-referrals';
const output = 'ranked-contacts';
const local = process.argv.includes('--rest') ? undefined : openKernelSession();
const kernel = local ?? connectApplicationServer();
// The REST host outlives the example. Keep its demo graphs out of the user's catalog.
const session = local ? exampleSession : {
  user: { username: 'contact-demo', isAdmin: false }, databaseId: 'contact-demo',
};
const client = createAbsoluteFormClient(kernel, session);

async function jobs() {
  const result = await kernel.run({ model: { id: 'gds.task.snapshot' }, input: { op: 'task.snapshot' } });
  if (!result.ok) throw result.error;
  return TaskSnapshotSchema.parse(result.output).jobs.filter(job => job.owner === session.user.username);
}

async function jobIds() {
  return new Set((await jobs()).map(job => job.id));
}

const program = {
  gdsl: { name: 'form.program', attributes: { 'form.logic': 'MVC' } },
  sdsl: [{ name: 'MVC', version: '1' }],
  shape: {
    required_fields: fields.filter(f => f.required).map(f => f.id),
    optional_fields: fields.filter(f => !f.required).map(f => f.id),
    type_constraints: Object.fromEntries(fields.map(f => [f.id, 'string'])),
    validation_rules: Object.fromEntries(fields.map(f => [f.id, f.kind])),
  },
  applicationForms: [{
    name: contact.specification.models[0].label, domain: contact.specification.id,
    features: fields.map(f => f.id + (f.required ? '' : '?') + ': string'),
  }],
  morph: { patterns: ['algo.pagerank', 'form.return'] },
};

async function run(outputGraphName?: string) {
  const input = {
    ...session, graphName, outputGraphName, program, mode: 'mutate',
    opInputs: { pagerank: { mutateProperty: 'rank', maxIterations: 50 } },
  };
  const before = await jobIds();
  const preview = await previewForm(kernel, input);
  assert.deepEqual(await jobIds(), before);
  const result = await kernel.run({
    model: { id: 'gds.form_eval.evaluate' }, input: { ...input, facade: 'form_eval', op: 'evaluate' },
  });
  if (!result.ok) throw result.error;
  const form = FormReflectionSchema.parse({ ok: true, op: 'evaluate', data: result.output });
  const receipt = form.task_job_receipt;
  assert.ok(receipt);
  // The daemon can evict older entries while recording a new job.
  const added = (await jobs()).filter(job => !before.has(job.id));
  assert.equal(added.length, 1);
  const [job] = added;
  assert.ok(job?.gdsl);
  assert.equal(receipt.jobId, job.id);
  assert.equal(receipt.state, 'succeeded');
  assert.equal(receipt.state, job.state);
  assert.equal(receipt.persistedGraph, outputGraphName);
  assert.equal(form.run_report.linkedFormId, preview.linkedFormId);
  assert.deepEqual(form.linked_form?.linkReport.logicBinding, preview.logicBinding);
  assert.deepEqual(preview.task?.gdsl, job.gdsl);
  console.log(outputGraphName ?? 'In memory', '· job', job.state, '· Form', form.run_report.terminalDisposition);
  return { preview, form };
}

try {
  await client.graphStore.put(graphName, {
    nodes: contacts.map((_, id) => id),
    relationships: links.map(([source, target]) => ({ type: 'REFERS_TO', source, target })),
  });
  const before = await jobIds();
  const inspection = await previewForm(kernel, {
    ...session, graphName,
    program: { ...program, morph: { patterns: ['graphframe.determine', 'form.return'] } },
  });
  assert.deepEqual(inspection.graph, { name: graphName, nodes: contacts.length, links: links.length });
  assert.equal(inspection.task, null);
  assert.deepEqual(await jobIds(), before);
  console.log('GraphFrame selected', inspection.graph.nodes, 'contacts and', inspection.graph.links, 'links · no task');

  const ephemeral = await run();
  assert.equal(ephemeral.form.run_report.terminalDisposition, 'succeeded');
  assert.equal(ephemeral.form.run_report.returnJudgment?.satisfied, true);
  const published = await run(output);
  assert.equal(published.form.run_report.terminalDisposition, 'return_contract_failed');
  const judgment = published.form.run_report.returnJudgment;
  assert.equal(judgment?.executionSucceeded, true);
  assert.equal(judgment.satisfied, false);
  assert.deepEqual(judgment?.missingEvidenceKinds, ['dataset_artifact']);
  console.log(judgment?.rationale);

  const { results } = await client.graphStoreCatalog.streamNodeProperties(output, { nodeProperties: ['rank'] });
  const scores = results.map(({ nodeId, propertyValue }) => {
    assert.ok(contacts[nodeId] && typeof propertyValue === 'number' && Number.isFinite(propertyValue));
    return { name: contacts[nodeId].name, score: propertyValue };
  }).sort((a, b) => b.score - a.score);
  assert.equal(scores.length, contacts.length);
  assert.equal(new Set(scores.map(row => row.name)).size, contacts.length);
  assert.equal(scores[0].name, 'Astra');
  console.table(scores);

  if (process.argv.includes('--record')) {
    const file = new URL('./dashboard/app/data/contact-referrals.json', import.meta.url);
    await writeFile(file, JSON.stringify({ ephemeral, published: { ...published, scores } }, null, 2) + '\n');
    console.log('Saved the Dashboard example', file.pathname);
  }
} finally {
  local?.close();
}
