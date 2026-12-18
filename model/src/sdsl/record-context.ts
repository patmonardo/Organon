import { AgentController } from './agent-controller';
import { AgentModel } from './agent-model';
import { EssenceAgentRuntime } from './agent-runtime';
import { AgentView, type ContextDocument } from './agent-view';
import { traceFactId, type FactTraceEvent } from './fact-trace';
import type { RecordSpec } from './record-model';
import { recordPlanAccess } from './record-plan';
import type { FormShape } from './types';

// A controller can query both Features and Plans. Only Features count as
// input fields, and reads/writes describe access rather than inference.
type RecordAgentShape = FormShape & {
  recordSchema: ContextDocument['schema'];
  access: NonNullable<ContextDocument['dependencies']>;
};

class RecordAgentView extends AgentView<RecordAgentShape> {
  protected override renderSchema() {
    return this.getModel().getShape().recordSchema;
  }

  protected override renderDependencies() {
    return this.getModel().getShape().access;
  }
}

class RecordAgentController extends AgentController<RecordAgentShape> {
  constructor(model: AgentModel<RecordAgentShape>, readonly events: FactTraceEvent[]) {
    super(model);
  }

  override getView() {
    return new RecordAgentView(this.getModel(), this.getMode());
  }

  trace(fieldId: string) {
    if (!fieldId) return null;
    const query = this.query({ fieldId });
    if (query.count !== 1) return null;

    const context = this.toContext();
    const fact = context.facts.find(item => item.id === fieldId);
    const event = this.events.find((item, index) => traceFactId(item, index) === fieldId);
    if (!fact || !event) throw new Error('Missing record declaration event or Agent fact.');

    const dependencies = context.dependencies?.filter(edge => edge.from === fieldId || edge.to === fieldId) ?? [];
    return { event, query, fact, dependencies, context };
  }
}

// One bus per projection. Only declarations cross it, never record values or handlers.
type Declaration = { modelId: string; id: string; label: string };

// A Plan can read Features of another Model. Use qualified ids throughout
// the bus projection so Customer.email and Contact.email remain distinct.
export function declarationAgent<P extends Declaration>(spec: {
  id: string; title: string;
  features: Array<Declaration & { required: boolean }>;
  plans: P[];
}, accessFor: (plan: P) => { effect: 'reads' | 'writes'; featureIds: string[] }) {
  const { id, title, features, plans } = spec;
  const count = features.length + plans.length;
  const runtime = new EssenceAgentRuntime({ maxEvents: count });
  const publish = (
    kind: 'sdsl.FeatureSpec' | 'sdsl.PlanSpec',
    declaration: typeof features[number] | typeof plans[number],
  ) => {
    runtime.publish({
      kind,
      payload: declaration,
      meta: {
        factStore: {
          store: 'sdsl', op: 'assert', kind: declaration.label,
          ids: [`${declaration.modelId}.${declaration.id}`],
        },
      },
    });
  };
  for (const feature of features) publish('sdsl.FeatureSpec', feature);
  for (const plan of plans) publish('sdsl.PlanSpec', plan);
  const { schema, facts } = runtime.toContext({
    schema: { id, name: title, description: plans.length ? 'Declared model features and plans' : 'Declared model features' },
    maxFacts: count,
  });

  const featureId = (f: Declaration) => `sdsl.FeatureSpec:${f.modelId}.${f.id}`;
  schema.fieldCount = features.length;
  schema.requiredFields = features.filter(f => f.required).map(featureId);
  schema.optionalFields = features.filter(f => !f.required).map(featureId);
  const access = plans.flatMap(plan => {
    const { effect, featureIds } = accessFor(plan);
    return featureIds.map(name => ({
      from: `sdsl.PlanSpec:${plan.modelId}.${plan.id}`,
      to: `sdsl.FeatureSpec:${name}`,
      type: effect,
    }));
  });
  const model = new AgentModel<RecordAgentShape>({
    id, name: title, recordSchema: schema, access,
    fields: facts.map(({ id, type, label }) => ({
      id, type, label, required: schema.requiredFields.includes(id), disabled: false,
    })),
  }, Object.fromEntries(facts.map(fact => [fact.id, fact.value])));
  for (const fact of facts) {
    if (fact.provenance) model.setProvenance(fact.id, { type: fact.provenance });
  }
  return new RecordAgentController(model, runtime.snapshot());
}

export function recordAgent(spec: RecordSpec) {
  return declarationAgent(spec, plan => {
    const { effect, featureIds } = recordPlanAccess(spec, plan);
    return { effect, featureIds: featureIds.map(id => `${plan.modelId}.${id}`) };
  });
}

export function recordContext(spec: RecordSpec) {
  return recordAgent(spec).toContext();
}
