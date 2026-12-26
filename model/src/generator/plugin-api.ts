import { apiName, pluginMethodId, type PluginRegistry } from '../sdsl/plugin-api';

// Emit named methods with their actual schema references. Never serialize Zod
// refinements into source, or import a database or Kernel during generation.
export function pluginApiSource(registry: PluginRegistry) {
  const reads: string[] = [];
  const plugins = Object.entries(registry).map(([id, methods]) => {
    const key = JSON.stringify(id);
    for (const [method, contract] of Object.entries(methods)) {
      const name = pluginMethodId(id, method);
      if (contract.inspectable) reads.push(`    [${JSON.stringify(name)}, api.${name}.fromJson],`);
    }
    const bindings = Object.keys(methods).map(method =>
      `      ${method}: bindOperation(operations[${key}].${method}, handlers[${key}].${method}),`);
    return `    ${apiName(id)}: {\n${bindings.join('\n')}\n    },`;
  });
  return `import { bindOperation, type PluginHandlers } from '@sdk/sdsl/plugin-api';
import { operations } from '../plugin-api';

export function createStudioApi(handlers: PluginHandlers<typeof operations>) {
  return {
${plugins.join('\n')}
  };
}

export type StudioApi = ReturnType<typeof createStudioApi>;

export function inspectorReads(api: StudioApi) {
  return new Map<string, (payload: unknown) => Promise<unknown>>([
${reads.join('\n')}
  ]);
}
`;
}
