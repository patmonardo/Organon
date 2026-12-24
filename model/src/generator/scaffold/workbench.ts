import { createElement, type ComponentType } from 'react';
import { WorkbenchSchema, type WorkbenchDesign } from '../../schema/workbench';
import { WorkbenchPage } from '../../graphics/workbench/page';

// Resolve the design once. Each binding projects the Model into its own props.
export function buildWorkbench<Model>(
  input: WorkbenchDesign,
  components: Record<string, ComponentType<{ model: Model }>>,
) {
  const design = WorkbenchSchema.parse(input);
  const registry = new Map(Object.entries(components));
  const bindings = design.components.map(key => {
    const Component = registry.get(key);
    if (!Component) throw new Error(`Unknown Workbench component "${key}"`);
    return { key, Component };
  });

  function View({ model }: { model: Model }) {
    const children = bindings.map(({ key, Component }) => createElement(Component, { key, model }));
    return createElement(WorkbenchPage, { design, children });
  }

  return { design, View };
}
