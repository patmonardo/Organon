import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';
import { buildWorkbench } from '../src/generator/scaffold/workbench';

const design = { id: 'study', title: 'Study', components: ['Count', 'Name'] };

describe('Model Workbench Builder', () => {
  it('projects each Model through just the selected components in declaration order', () => {
    const unused = vi.fn(() => null);
    const { View, design: plan } = buildWorkbench<{ title: string; count: number }>(design, {
      Name: ({ model }) => <span>{model.title}</span>,
      Count: ({ model }) => <b>{model.count}</b>,
      Unused: unused,
    });
    expect(JSON.parse(JSON.stringify(plan))).toEqual(design);
    const page = (title: string, count: number) => renderToStaticMarkup(<View model={{ title, count }} />);
    expect(page('Forms', 2)).toContain('<b>2</b><span>Forms</span>');
    expect(page('Plans', 3)).toContain('<b>3</b><span>Plans</span>');
    expect(unused).not.toHaveBeenCalled();
  });

  it('rejects empty, ambiguous and unbound designs before rendering', () => {
    const bind = (components: string[]) => buildWorkbench({ ...design, components }, { Count: () => null });
    expect(() => bind([])).toThrow();
    expect(() => bind(['Count', ' Count '])).toThrow(/distinct/);
    expect(() => bind(['Count', 'Missing'])).toThrow(/Missing/);
    expect(() => bind(['toString'])).toThrow(/toString/);
  });
});
