import { z } from 'zod';
import { gdsApplicationOperationId } from '../../schema/common';
import { invokeKernelModel, type KernelPort, type KernelRunResult } from '../core/kernel-port';
import { createCollectionService } from '../collections';
import { mockKernel } from '../core/kernel-session';
import { agreesWithFormDB, GivenFormSevenFoldTraceSchema, hasFormDBReferences, PreparedGivenFormsSchema } from '../../schema/form-trace';
import { GdsFormOperations, isGdsFormEvalCall, LogicBindingSchema, matchesLogicBinding } from '../../schema/program';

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

const previewTrace = z.object({
  givenForms: PreparedGivenFormsSchema,
  logicBinding: LogicBindingSchema.nullish(),
  selectedForms: z.array(z.string()),
});
const evaluationTrace = z.object({ proof: z.object({ programForm: z.object({
  pre_eval: z.object({ given_forms: z.array(GivenFormSevenFoldTraceSchema) }),
  linked_form: z.object({ linkReport: z.object({ logicBinding: LogicBindingSchema.optional() }) }).optional(),
}) }) });

// Capture the submitted identities before dispatch. An editor can change
// the Program while a remote request is pending or paused in the Monitor.
function reflection(op: 'preview' | 'evaluate', program: FormInput<'preview'>['program']) {
  const { applicationForms = [], selectedForms } = program;
  const bound = applicationForms.some(app => hasFormDBReferences(app.specifications) &&
    (!selectedForms?.length || (app.name && selectedForms.includes(app.name))));
  if (!bound) return;
  const target = program.gdsl?.attributes?.['form.logic'];
  const sdsl = program.sdsl?.map(({ name, version }) => ({ name, version }));
  const selected = selectedForms?.slice();
  const apps = applicationForms.map(({ name, specifications }) => ({ name, specifications: { ...specifications } }));
  return (output: unknown) => {
    const preview = op === 'preview' ? previewTrace.parse(output) : undefined;
    const evaluated = op === 'evaluate' ? evaluationTrace.parse(output).proof.programForm : undefined;
    const binding = preview?.logicBinding ?? evaluated?.linked_form?.linkReport.logicBinding;
    if (target && !matchesLogicBinding(target, sdsl, binding)) {
      throw new Error('The Kernel binding disagrees with the submitted SDSL declaration.');
    }
    const rows = preview?.givenForms ?? evaluated!.pre_eval.given_forms;
    if (preview && (preview.selectedForms.length !== rows.length ||
        rows.some((row, i) => row.application_form !== preview.selectedForms[i]))) {
      throw new Error('The preview trace disagrees with the selected Application Forms.');
    }
    if (!agreesWithFormDB(apps, selected, rows)) {
      throw new Error('The Kernel trace disagrees with the submitted FormDB declaration.');
    }
  };
}

export function createFormService(port: KernelPort): FormService {
  function bind<Op extends FormOperation>(op: Op, check?: (input: FormInput<Op>) => ((output: unknown) => void) | undefined) {
    return async (input: FormInput<Op>) => {
      const call = formCall(op, input);
      const verify = check?.(input);
      const result = await invokeKernelModel(port, call);
      if (result.ok) verify?.(result.output);
      return result;
    };
  }
  return {
    catalog: bind('catalog'),
    savedCatalog: bind('savedCatalog'),
    saveCatalog: bind('saveCatalog'),
    preview: bind('preview', input => reflection('preview', input.program)),
    evaluate: bind('evaluate', input => reflection('evaluate', input.program)),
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

export type LogicApi<Port extends KernelPort = KernelPort> = {
  readonly kernel: Port;
  form: FormService;
  collections: ReturnType<typeof createCollectionService>;
};

export function createLogicApi<Port extends KernelPort>(kernel: Port): LogicApi<Port> {
  return { kernel, form: createFormService(kernel), collections: createCollectionService(kernel) };
}
