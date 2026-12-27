import { randomUUID } from 'node:crypto';
import { expect, it } from 'vitest';
import { FormDB } from '../../src/repository/formdb';
import { defaultConnection } from '../../src/repository/neo4j-client';
import supplier from '../../examples/formdb.json';

// The invoice seed leaves toAspects empty. Supply two explicit Aspects for this trial.
function invoices() {
  const ids = ['invoice-1', 'invoice-2', 'invoice-3', 'invoice-4'];
  const laws = [
    { property: 'customer-law', aspect: 'customer-membership' },
    { property: 'status-law', aspect: 'status-transition' },
  ];
  const principle = { form: 'invoice', context: 'billing', morph: 'inspect' };
  return new FormDB({
    forms: [{ id: 'invoice', name: 'Invoice', fields: [] }],
    contexts: [{ id: 'billing', type: 'context.business', facets: {
      conditions: [{ id: 'amount', constraint: 'invoice.amount > 0' }],
    } }],
    morphs: [{ id: 'inspect', type: 'check', config: { patterns: ['form.return'] } }],
    entities: ids.map(id => ({ id, type: 'invoice', formId: 'invoice' })),
    properties: laws.map(({ property, aspect }) => ({
      id: property, type: 'property.business',
      facets: { mediates: { fromEntities: ids, toAspects: [aspect] } },
    })),
    aspects: laws.map(({ aspect }) => ({ id: aspect, type: 'invoice.aspect' })),
    givenForms: ids.flatMap(entity => laws.map(law => ({
      id: entity + '.' + law.aspect, principle, law: { entity, ...law },
    }))),
  });
}

const middle = `
  MATCH (c:ContextTrial {trial: $trial, pillar: 'Context'})-[cp:CORRESPONDS_TO]->(p:ContextTrial {pillar: 'Property'})
  MATCH (e:ContextTrial {pillar: 'Entity'})-[ep:LAW]->(p)-[pa:LAW]->(a:ContextTrial {pillar: 'Aspect'})`;

// Stage the existing FormDB projection in a rollback-only transaction.
// The six record repositories do not write these GivenForm links themselves.
const connected = await defaultConnection.verifyConnectivity();
it.skipIf(!connected).each([
  { name: 'Supplier', db: new FormDB(supplier), paths: 1 },
  { name: 'Invoice', db: invoices(), paths: 128 },
])('resolves one Entity and Aspect per Context–Property correspondence in $name', async ({ db, paths }) => {
  const { nodes, links } = db.graph();
  const trial = randomUUID();
  const session = defaultConnection.getSession();
  const tx = session.beginTransaction();
  try {
    await tx.run(`
      UNWIND $nodes AS n
      CREATE (:ContextTrial {trial: $trial, id: n.id, pillar: n.label, key: n.key})`,
    { trial, nodes });
    for (const kind of ['CORRESPONDS_TO', 'LAW']) {
      await tx.run(`
        UNWIND $links AS l
        MATCH (s:ContextTrial {trial: $trial, id: l.source}), (t:ContextTrial {trial: $trial, id: l.target})
        CREATE (s)-[:${kind} {givenForm: l.givenForm}]->(t)`,
      { trial, links: links.filter(link => link.kind === kind) });
    }
    const unscoped = await tx.run(middle + ' RETURN count(*)', { trial });
    expect(unscoped.records[0].get(0)).toBe(paths);
    const result = await tx.run(middle + `
      WHERE cp.givenForm = ep.givenForm AND cp.givenForm = pa.givenForm
      RETURN cp.givenForm AS given, c.key AS context, e.key AS entity,
             p.key AS property, a.key AS aspect ORDER BY given`, { trial });
    const expected = db.toJSON().givenForms.map(({ id, principle, law }) => ({
      given: id, context: principle.context, entity: law.entity, property: law.property, aspect: law.aspect,
    })).sort((a, b) => a.given.localeCompare(b.given));
    expect(result.records.map(row => row.toObject())).toEqual(expected);
  } finally {
    try { await tx.rollback(); } finally { await session.close(); }
  }
});
