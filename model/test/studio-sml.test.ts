import { expect, it, vi } from 'vitest';
import { mockFormKernel } from '@organon/logic';
import { FeatureProposal } from '../src/sdsl/analytics-sml';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import study from '../../gds/fixtures.old/collections/dataset/metaframe/dataset_mf_feature_dag.json';

function scenario() {
  const { proposal, admitted, refusals, columns } = study.cases[1];
  const model = FeatureProposal.parse(proposal);
  const graphName = 'studio-inline';
  const linkedFormId = 'feature-test';
  const preview = vi.fn(() => ({ ok: true as const, output: {
    version: 1, operator: 'form_server.prepare', linkedFormId, state: 'ready_for_evaluation',
    selectedForms: [], logicBinding: null, task: {
      graphName, nodeCount: model.values.length, relationshipCount: 0, outputGraphName: null,
      stages: ['pipeline::GraphFrameCompute'], outputs: ['graphframe.compute.result'],
      gdsl: { version: 1, componentCount: 1, components: [
        { index: 0, component: 'analytics.sml', mode: 'stream', intension: 'analytic', requires: [] },
      ] },
      modelReview: {
        model: 'counts', order: study.order, revision: null,
        features: study.authored.map(name => ({ name, modality: 'Unknown', ground: '', downstream: [] })),
        links: study.links.map(link => ({ ...link, typing: { status: 'untyped' } })),
      },
    },
  } }));
  const rows = {
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], frame: 'MetaFrame',
    input: null, rowCount: model.values.length, facts: { mode: 'Fit', admitted: admitted.length, refused: refusals.length },
    result: { order: study.order, links: study.links, admitted, refusals, columns: structuredClone(columns), truncated: false },
  };
  const evaluate = vi.fn(() => ({ ok: true as const, output: { graphName, proof: { programForm: {
    run_report: { linkedFormId, terminalDisposition: 'succeeded' },
    task_job_receipt: { jobId: 'job', succeeded: true, pipelineOutputs: [{ component: 'analytics.sml', rows }] },
  } } } }));
  const kernel = mockFormKernel('sml', { preview, evaluate });
  return { sml: studioApi({ kernel }).analytics.sml, model, preview, evaluate, rows };
}

it('previews the Kernel order without starting a job and preserves downstream refusals', async () => {
  const { sml, model, preview, evaluate } = scenario();
  await expect(sml.preview({ ...model, values: [] })).rejects.toThrow();
  expect(preview).not.toHaveBeenCalled();
  const prepared = await sml.preview(model);
  expect(prepared.task.modelReview.order).toEqual(study.order);
  expect(prepared.task.modelReview.order).not.toEqual(study.authored);
  expect(evaluate).not.toHaveBeenCalled();
  const result = await sml.evaluate(model);
  expect(preview).toHaveBeenCalledTimes(2);
  expect(evaluate).toHaveBeenCalledWith(expect.objectContaining({
    opInputs: { 'analytics.sml': { model } },
  }), 1);
  expect(result.stage.result.refusals).toEqual(study.cases[1].refusals);
  expect(result.stage.result.columns).toEqual(study.cases[1].columns);
});

it('rejects a receipt that substitutes input values or changes the scheduled order', async () => {
  const { sml, model, rows } = scenario();
  rows.result.columns[0].values[0]++;
  await expect(sml.evaluate(model)).rejects.toThrow(/receipt/);
  rows.result.columns[0].values[0]--;
  rows.result.order = [...study.order].reverse();
  await expect(sml.evaluate(model)).rejects.toThrow(/receipt/);
});
