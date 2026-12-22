import type { z } from 'zod';
import { invokeKernelModel, type KernelPort, type KernelRunResult } from '../core/kernel-port';
import { GdsFormOperations } from '../../schema/program';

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

export type LogicApi = { readonly kernel: KernelPort; form: FormService };

export function createLogicApi(kernel: KernelPort): LogicApi {
  return { kernel, form: createFormService(kernel) };
}
