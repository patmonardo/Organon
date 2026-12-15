import { z } from 'zod';
import { LogicBindingSchema } from './form-preview';
import { contextFromFactTrace, type FactTraceEvent } from './fact-trace';

const names = z.array(z.string());
const evaluation = z.enum(['Pending', 'Succeeded', 'Failed']);
const count = z.number().int().nonnegative();

// The VM projects the same principle through each selected ApplicationForm.
// These are the seven coordinates recorded by GivenFormSevenFoldTrace.
const projection = z.object({
  application_form: z.string(),
  principle_shape: z.literal('principle.shape'),
  principle_context: z.literal('principle.context'),
  principle_morph: z.literal('principle.morph'),
  effect_entity: z.string(),
  effect_property: z.string(),
  effect_aspect: z.string(),
  monadic_evaluation: evaluation,
});

const programForm = z.object({
  contract: z.object({
    gdsl: z.object({ name: z.string() }),
    form: z.object({
      shape: z.object({
        required_fields: names, optional_fields: names,
        type_constraints: z.record(z.string(), z.string()),
        validation_rules: z.record(z.string(), z.string()),
      }),
      context: z.object({
        runtime_strategy: z.string(), dependencies: names, conditions: names, execution_order: names,
      }),
      morph: z.object({ patterns: names }),
    }),
    application_forms: z.array(z.object({
      name: z.string(), domain: z.string(), features: names, patterns: names,
    })),
  }),
  pre_eval: z.object({ given_forms: z.array(projection) }),
  evaluation_slot: z.object({ state: evaluation }),
  organic_unity: z.object({ status: z.enum(['Coherent', 'Illusory']), reasons: names }),
  operation_receipts: z.array(z.object({
    operationSequence: count, operation: z.string(), evidenceKind: z.string(),
    status: z.enum(['prepared', 'delegated', 'deferred', 'executed']),
  })),
  linked_form: z.object({
    linkReport: z.object({ logicBinding: LogicBindingSchema.optional() }),
  }).optional(),
  task_job_receipt: z.object({
    persistedGraph: z.string().optional(),
    jobId: z.string(), state: z.enum(['accepted', 'running', 'succeeded', 'failed', 'canceled']),
  }).nullable(),
  run_report: z.object({
    runId: z.string().min(1),
    linkedFormId: z.string(),
    terminalDisposition: z.enum([
      'running', 'succeeded', 'operator_failed', 'task_failed',
      'return_contract_failed', 'canceled', 'form_vm_fault',
    ]),
    returnJudgment: z.object({
      satisfied: z.boolean(), executionSucceeded: z.boolean(),
      missingEvidenceKinds: names, rationale: z.string(),
    }).nullable(),
  }),
});

// A recorded projection can be read without retaining the full Kernel response.
export const RecordedFormSchema = programForm.extend({
  graph: z.object({ name: z.string(), nodes: count, links: count }),
});

// Select only the evidence used by the two views. A successful TSJSON call
// can still report a failed Form, and a job can succeed without a valid return.
export const FormReflectionSchema = z.object({
  ok: z.literal(true),
  op: z.literal('evaluate'),
  data: z.object({
    operator: z.literal('form_server.run'),
    graphName: z.string(), nodeCount: count, relationshipCount: count,
    proof: z.object({ programForm }),
  }),
}).transform(({ data }) => ({
  graph: { name: data.graphName, nodes: data.nodeCount, links: data.relationshipCount },
  ...data.proof.programForm,
}));

export type FormReflection = z.output<typeof FormReflectionSchema>;

export function formContext(form: FormReflection, source: 'example' | 'file', evidence: FactTraceEvent[] = []) {
  const { runId } = form.run_report;
  const context = contextFromFactTrace([{
    kind: 'form.Evaluation',
    payload: form,
    meta: { factStore: { store: 'FormServer', op: 'index', kind: form.contract.gdsl.name, ids: [runId] } },
  }, ...evidence], { schema: { id: 'form_eval.evaluate', name: 'Form evaluation' } });
  return { source, context };
}
