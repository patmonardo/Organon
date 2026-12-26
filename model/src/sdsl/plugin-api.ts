import { z } from 'zod';

// A contract is independent of the Model that implements it. The same Zod
// instances serve the compiler, the TSJSON boundary and Studio's inspector.
export type PluginOperation = {
  request: z.ZodType;
  response: z.ZodType;
  example: unknown;
  description: string;
  source: string;
  inspectable?: boolean;
  preserveInput?: boolean;
};
export type PluginRegistry = Record<string, Record<string, PluginOperation>>;
export const PluginName = z.string().regex(/^[a-z]+$/, 'Use one lowercase word for a Plugin name');

export function operation<const I extends z.ZodType, const O extends z.ZodType>(
  source: string, description: string, request: I, response: O, example: z.input<I>,
) {
  return { source, description, request, response, example };
}

// Explicit opt-in for reads that the Studio inspector may dispatch.
export function inspectorRead<const I extends z.ZodType, const O extends z.ZodType>(
  ...args: Parameters<typeof operation<I, O>>
) {
  return { ...operation(...args), inspectable: true };
}

// Form ports own their defaults. Validate the submitted payload without
// materializing defaults or dropping extension fields at the Agent boundary.
export function wireOperation<const I extends z.ZodType, const O extends z.ZodType>(
  ...args: Parameters<typeof operation<I, O>>
) {
  return { ...operation(...args), preserveInput: true as const };
}

const json = z.json();

export function registerPlugins<const R extends PluginRegistry>(registry: R): R {
  for (const [id, methods] of Object.entries(registry)) {
    if (!PluginName.safeParse(id).success || id in Object.prototype) {
      throw new Error('Invalid or duplicate Plugin API name ' + id);
    }
    if (!Object.keys(methods).length) throw new Error('Empty Plugin API ' + id);
    for (const [method, contract] of Object.entries(methods)) {
      if (!/^[a-z][a-zA-Z0-9]*$/.test(method) || method in Object.prototype) {
        throw new Error('Invalid Plugin method ' + id + '.' + method);
      }
      contract.request.parse(json.parse(contract.example));
    }
  }
  return registry;
}

export function apiName(id: string) {
  return PluginName.parse(id);
}

// The Directory and the generated API use the same Plugin name.
export function pluginMethodId(plugin: string, method: string) {
  return apiName(plugin) + '.' + method;
}

type Request<C extends PluginOperation> = C extends { preserveInput: true }
  ? z.input<C['request']> : z.output<C['request']>;

type Handler<C extends PluginOperation> = (input: Request<C>) =>
  z.output<C['response']> | Promise<z.output<C['response']>>;

export type PluginHandlers<R extends PluginRegistry> = {
  [P in keyof R]: { [M in keyof R[P]]: Handler<R[P][M]> };
};

export function bindOperation<C extends PluginOperation>(contract: C, handle: Handler<C>) {
  const fromJson = async (payload: unknown): Promise<z.output<C['response']>> => {
    const raw = json.parse(payload);
    const input = contract.request.parse(raw);
    const output = await handle((contract.preserveInput ? raw : input) as Request<C>);
    const result = z.parse<C['response']>(contract.response, output);
    json.parse(result);
    return result;
  };
  return Object.assign((payload: z.input<C['request']>) => fromJson(payload), { fromJson });
}

const source = z.object({ port: z.string().min(1), mode: z.enum(['live', 'mock', 'replay', 'unknown']) });
export const agentResult = <S extends z.ZodType>(output: S) => z.discriminatedUnion('ok', [
  z.object({ ok: z.literal(true), source, output }),
  z.object({ ok: z.literal(false), source, error: z.json() }),
]);
