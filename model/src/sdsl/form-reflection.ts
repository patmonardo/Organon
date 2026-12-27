import { z } from 'zod';
import { FormSpecificationsSchema, GivenFormSevenFoldTraceSchema, agreesWithFormDB,
  matchesLogicBinding, MonadicEvaluationSchema } from '@organon/logic';
import { LogicBindingSchema } from './form-preview';
import { contextFromFactTrace, type FactTraceEvent } from './fact-trace';

const names = z.array(z.string());
const count = z.number().int().nonnegative();
const attributes = z.record(z.string(), z.string());
// Older Dashboard recordings retained only the specification name.
const specification = z.object({
  name: z.string(), version: z.string().nullable().optional(), attributes: attributes.optional(),
});

// Declaration addresses survive VM phase sorting. Mirror ProgramFeatureId and
// FormVmOperationKind without admitting unrelated fields from a local file.
const sourceFeature = z.discriminatedUnion('origin', [
  z.object({ origin: z.literal('gdsl') }),
  z.object({ origin: z.enum(['sdsl', 'base_pattern', 'context_dependency', 'context_condition']), index: count }),
  z.object({ origin: z.literal('application_form'), name: z.string() }),
  z.object({ origin: z.literal('application_pattern'), name: z.string(), index: count }),
]);
const binding = z.object({ binding: z.string() });
const operation = z.object({
  sequence: count,
  sourcePattern: z.string().nullable(),
  sourceApplication: z.string().nullable(),
  sourceFeature: sourceFeature.optional(),
  kind: z.union([
    z.literal('establish_principle'),
    z.object({ project_application: z.object({ application_form: z.string() }) }),
    z.object({ determine_graph: binding }),
    z.object({ constitute_task: binding }),
    z.object({ execute_task: z.object({ runtime: z.string() }) }),
    z.object({ invoke_operator: z.object({ service: z.string(), operator: z.string() }) }),
    z.object({ collect_evidence: binding }),
    z.object({ return_form: binding }),
    z.object({ deferred_compatibility: z.object({ pattern: z.string() }) }),
  ]),
});

const programForm = z.object({
  contract: z.object({
    gdsl: specification,
    sdsl: z.array(specification).optional(),
    selected_forms: names.optional(),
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
      specifications: FormSpecificationsSchema.optional(),
    })),
  }),
  pre_eval: z.object({ given_forms: z.array(GivenFormSevenFoldTraceSchema) }),
  evaluation_slot: z.object({ state: MonadicEvaluationSchema }),
  organic_unity: z.object({ status: z.enum(['Coherent', 'Illusory']), reasons: names }),
  operation_receipts: z.array(z.object({
    operationSequence: count, operation: z.string(), evidenceKind: z.string(),
    status: z.enum(['prepared', 'delegated', 'deferred', 'executed']),
  })),
  linked_form: z.object({
    formId: z.string().optional(),
    operations: z.array(operation).optional(),
    linkReport: z.object({
      logicBinding: LogicBindingSchema.optional(),
      bindings: z.array(z.object({
        pattern: z.string(), operationSequence: count,
        status: z.enum(['linked', 'deferred_compatibility']), rationale: z.string(),
      })).optional(),
      deferredPatterns: names.optional(),
    }),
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
}).refine(({ contract, pre_eval }) => agreesWithFormDB(
  contract.application_forms, contract.selected_forms, pre_eval.given_forms,
), 'The sevenfold trace differs from the Application Form.').refine(({ contract, linked_form }) => {
  const target = contract.gdsl.attributes?.['form.logic'];
  return !target || matchesLogicBinding(target, contract.sdsl, linked_form?.linkReport.logicBinding);
}, 'The recorded SDSL differs from the governing logic.');

// A recorded projection can be read without retaining the full Kernel response.
export const RecordedFormSchema = programForm.safeExtend({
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

export function formTrace(form: FormReflection, evidence: FactTraceEvent[] = []): FactTraceEvent[] {
  const { runId } = form.run_report;
  return [{
    kind: 'form.Evaluation',
    payload: form,
    meta: { factStore: { store: 'FormServer', op: 'index', kind: form.contract.gdsl.name, ids: [runId] } },
  }, ...evidence];
}

export function formContext(form: FormReflection, source: 'example' | 'file', evidence: FactTraceEvent[] = []) {
  const context = contextFromFactTrace(formTrace(form, evidence), {
    schema: { id: 'form_eval.evaluate', name: 'Form evaluation' },
  });
  return { source, context };
}
