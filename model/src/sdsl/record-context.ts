import { EssenceAgentRuntime } from './agent-runtime';
import type { RecordSpec } from './record-model';
import { recordPlanAccess } from './record-plan';

// One bus per projection. Only declarations cross it, never record values or handlers.
export function recordContext(spec: RecordSpec) {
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
  const context = runtime.toContext({
    schema: { id, name: title, description: plans.length ? 'Declared model features and plans' : 'Declared model features' },
    maxFacts: count,
  });

  // Plans are facts about the controller. Only Features are record fields.
  const featureId = (name: string) => `sdsl.FeatureSpec:${spec.models[0].id}.${name}`;
  context.schema.fieldCount = features.length;
  context.schema.requiredFields = features.filter(f => f.required).map(f => featureId(f.id));
  context.schema.optionalFields = features.filter(f => !f.required).map(f => featureId(f.id));
  context.dependencies = plans.flatMap(plan => {
    const { effect, featureIds } = recordPlanAccess(spec, plan);
    return featureIds.map(name => ({
      from: `sdsl.PlanSpec:${plan.modelId}.${plan.id}`,
      to: featureId(name),
      type: effect,
    }));
  });
  return context;
}
