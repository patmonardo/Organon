import { GdsCollectionsOperations } from '@organon/logic';
import { GdsFormOperations } from '@organon/logic/dist/schema/program.js';
import { algorithmResults } from '../../algorithms';

// A Monitor model identifies the wire contract. Several Studio methods can
// issue the same call, and a mock or replay can have no Plugin caller at all.
export function runtimeContract(model: unknown) {
  if (typeof model !== 'string') return;
  for (const [id, { call }] of Object.entries(GdsCollectionsOperations)) {
    if (model === 'gds.collections.' + call.shape.op.value) {
      return { model, topic: id, methods: [id + '.collect'] };
    }
  }
  for (const [method, result] of Object.entries(algorithmResults)) {
    if (model === 'gds.algorithms.' + result.shape.algorithm.value) {
      return { model, topic: 'algorithms', methods: ['algorithms.' + method] };
    }
  }
  for (const [method, call] of Object.entries(GdsFormOperations)) {
    if (model !== 'gds.form_eval.' + call.shape.op.value) continue;
    const methods = ['formCatalog.' + method];
    if (method === 'preview') methods.push('analytics.preview');
    if (method === 'preview' || method === 'evaluate') methods.push('analytics.query');
    return { model, topic: 'form', methods };
  }
}
