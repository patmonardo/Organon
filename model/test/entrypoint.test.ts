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
