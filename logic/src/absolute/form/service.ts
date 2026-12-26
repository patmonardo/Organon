import type { z } from 'zod';
import { gdsApplicationOperationId } from '../../schema/common';
import { invokeKernelModel, type KernelPort, type KernelRunResult } from '../core/kernel-port';
import { mockKernel } from '../core/kernel-session';
import { GdsFormOperations, isGdsFormEvalCall } from '../../schema/program';

// Preserve the original routed call type for existing Absolute Form clients.
export type FormEvalCall = z.input<typeof GdsFormOperations.evaluate>;
export type FormOperation = keyof typeof GdsFormOperations;

// Omit the routing literals before adding the open TSJSON extension fields.
// Omit on a loose object alone loses its required properties to the index signature.
type FormFields<Op extends FormOperation> = typeof GdsFormOperations[Op]['shape'];
export type FormInput<Op extends FormOperation> =
  Omit<z.input<z.ZodObject<FormFields<Op>>>, 'facade' | 'op'> & Record<string, unknown>;

export type FormService = {
  [Op in FormOperation]: (input: FormInput<Op>) => Promise<KernelRunResult>;
};

// Build inspectable TSJSON before choosing a transport. Preserve extensions
// and leave omitted wire defaults to the Kernel. Routing belongs to the service.
export function formCall<Op extends FormOperation>(op: Op, input: FormInput<Op>) {
  const schema = GdsFormOperations[op];
  const call = { ...input, facade: schema.shape.facade.value, op };
  schema.parse(call);
  return call;
}

export function createFormService(port: KernelPort): FormService {
  function bind<Op extends FormOperation>(op: Op) {
    return async (input: FormInput<Op>) => invokeKernelModel(port, formCall(op, input));
  }
  return {
    catalog: bind('catalog'),
    savedCatalog: bind('savedCatalog'),
    saveCatalog: bind('saveCatalog'),
    preview: bind('preview'),
    evaluate: bind('evaluate'),
  };
}

// An authored scenario is a port. Production Form calls take the same route,
// and the monitor sees the same request envelope, whichever port is selected.
export type FormMock = {
  [Op in FormOperation]?: KernelRunResult | ((
    call: z.input<typeof GdsFormOperations[Op]>, occurrence: number,
  ) => KernelRunResult | Promise<KernelRunResult>);
};

export function mockFormKernel(name: string, replies: FormMock): KernelPort {
  const counts = new Map<FormOperation, number>();
  function respond<Op extends FormOperation>(
    op: Op, call: z.input<typeof GdsFormOperations[Op]>,
  ): KernelRunResult | Promise<KernelRunResult> {
    const reply: FormMock[Op] = replies[op];
    if (!reply) throw new Error(`Unscripted Form operation ${op} in ${name}`);
    if ('ok' in reply) return reply;
    const occurrence = (counts.get(op) ?? 0) + 1;
    counts.set(op, occurrence);
    return reply(call, occurrence);
  }
  return mockKernel(({ model, input }) => {
    if (!isGdsFormEvalCall(input) || model.id !== gdsApplicationOperationId(input)) {
      throw new Error('Inconsistent Form route ' + model.id);
    }
    return respond(input.op, input);
  }, name);
}

export type LogicApi<Port extends KernelPort = KernelPort> = { readonly kernel: Port; form: FormService };

export function createLogicApi<Port extends KernelPort>(kernel: Port): LogicApi<Port> {
  return { kernel, form: createFormService(kernel) };
}
