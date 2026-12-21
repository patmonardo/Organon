// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import ContactDesign from '../(controller)/contacts/design/page';
import { GET } from '../(controller)/contacts/schema/route';

afterEach(cleanup);

it('displays exactly the Contact plans published to the Agent without reading records', async () => {
  const { specification, context, shape } = await GET().json();
  render(<ContactDesign />);
  expect(screen.getByText('dashboard.contacts')).toBeTruthy();
  expect(shape.fields.map((field: { id: string }) => field.id)).toEqual(['name', 'email', 'address']);
  expect(context.schema.fieldCount).toBe(3);
  expect(specification.plans.map((p: { id: string }) => p.id)).toEqual(['list', 'search', 'create', 'edit', 'delete']);
  for (const plan of specification.plans) {
    const id = plan.modelId + '.' + plan.id;
    const row = screen.getByText(id).closest('details');
    expect(JSON.parse(row!.querySelector('pre')!.textContent!)).toEqual(plan);
    expect(context.facts).toContainEqual(expect.objectContaining({
      id: 'sdsl.PlanSpec:' + id, type: 'sdsl.PlanSpec', value: plan, provenance: 'asserted',
    }));
  }
});
