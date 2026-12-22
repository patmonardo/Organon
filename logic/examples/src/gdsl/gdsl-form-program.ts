/**
 * Example: Pure GDSL Form Program over TSJSON
 *
 * - Builds dataset-derived snapshot separately
 * - Sends pure Form Program payload to `form_eval.evaluate`
 * - Avoids SDSL model/feature specification as persisted graph structure
 */

/// <reference types="node" />

import { invokeKernelModel } from '@absolute/core';
import { createFormService, type FormInput } from '@absolute/form';
import { openKernelSession } from '../gds/_tsjson';

export async function runGdslFormProgramDemo() {
  const user = { username: 'copilot', isAdmin: true };
  const databaseId = 'db1';
  const graphName = `gdsl-${Date.now()}`;

  const datasetSnapshot = {
    nodes: [0, 1, 2, 3],
    relationships: [
      { type: 'NEXT', source: 0, target: 1, properties: { weight: 1 } },
      { type: 'NEXT', source: 1, target: 2, properties: { weight: 1 } },
      { type: 'NEXT', source: 2, target: 3, properties: { weight: 1 } },
      { type: 'SIMILAR', source: 0, target: 2, properties: { weight: 0.4 } },
    ],
  };

  const formProgramCall = {
    kind: 'ApplicationForm',
    user,
    databaseId,
    graphName,
    outputGraphName: `${graphName}-compiled`,
    program: {
      shape: {
        required_fields: ['graphName'],
      },
      context: {
        runtime_strategy: 'relative-form',
        conditions: ['gdsl-pure', 'dataset-projected'],
      },
      morph: {
        patterns: ['spec.validate', 'algo.pagerank'],
        steps: [
          { kind: 'form', op: 'spec.validate' },
          { kind: 'form', op: 'algo.pagerank' },
          { kind: 'judge', moment: 'reflection' },
        ],
      },
      applicationForms: [
        {
          name: 'centrality',
          domain: 'graph-ml',
          features: ['feature.centrality.pagerank'],
          patterns: ['algo.pagerank'],
          specifications: { binding: 'spec.pagerank' },
        },
      ],
      selectedForms: ['centrality'],
    },
    artifacts: {
      source: 'gdsl',
      ontology: 'active',
    },
  } satisfies FormInput<'evaluate'>;

  const kernel = openKernelSession();
  try {
    const seed = await invokeKernelModel(kernel, {
      kind: 'ApplicationForm', facade: 'graph_store', op: 'put',
      user, databaseId, graphName, snapshot: datasetSnapshot,
    });
    if (!seed.ok) throw seed.error;
    const form = createFormService(kernel);
    const preview = await form.preview(formProgramCall);
    if (!preview.ok) throw preview.error;
    console.log('Form preview', preview.output);
    const result = await form.evaluate(formProgramCall);
    if (!result.ok) throw result.error;
    console.log('Form evaluation', result.output);
  } finally {
    kernel.close();
  }
}

if (import.meta.url === `file://${process.argv[1]}`) {
  await runGdslFormProgramDemo();
}
