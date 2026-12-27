import { expect, it } from 'vitest';
import { defineModel, SqlEngine, sum } from '../src';

it('builds a parameterized SQL query from the public model and view API', () => {
  const invoices = defineModel({
    name: 'Invoices',
    source: 'invoices',
    measures: { total: sum('amount') },
  });
  const view = invoices.view({
    group_by: ['customer_id'],
    aggregate: ['total'],
    filter: { status: 'PAID' },
  });
  expect(new SqlEngine().toSelect(view)).toEqual({
    text: 'SELECT customer_id, SUM(amount) AS "total" FROM invoices WHERE status = $1 GROUP BY customer_id',
    params: ['PAID'],
  });
});

it('exposes SDSL from Model and checks the selected GDSL root in Logic', async () => {
  const model = await import('../src');
  const logic = await import('@organon/logic');
  expect(model.schema.SdslSpecificationSchema).toBe(model.SdslSpecificationSchema);
  expect(logic.schema).not.toHaveProperty('SdslSpecificationSchema');
  expect(logic.schema).not.toHaveProperty('SdslGdslIsomorphicClaimSchema');
  const root = logic.RootShapeReferenceSchema.parse({ id: 'order', stage: 'form' });
  const claim = {
    id: 'order-model',
    sdslShape: { id: 'order', dialect: 'record', kind: 'container', mapsTo: root, payload: { fields: [] } },
    gdslShapeRef: root,
    restriction: { requiredKeys: ['fields'], stageCompatibility: [{ sdslKind: 'container', gdslStage: 'form' }] },
  };
  expect(model.SdslGdslIsomorphicClaimSchema.parse(claim).gdslShapeRef).toEqual(root);
  expect(model.SdslGdslIsomorphicClaimSchema.safeParse({
    ...claim, gdslShapeRef: { ...root, stage: 'context' },
  }).success).toBe(false);
  expect(model.SdslGdslIsomorphicClaimSchema.safeParse({
    ...claim, sdslShape: { ...claim.sdslShape, payload: {} },
  }).success).toBe(false);
});
