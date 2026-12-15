import { EssenceAgentRuntime } from './agent-runtime';
import type { RecordSpec } from './record-model';

// A fresh bus scopes each projection to the supplied declarations.
// The payload is the Feature definition, never an instance's value.
export function recordContext({ id, title, features }: RecordSpec) {
  const runtime = new EssenceAgentRuntime({ maxEvents: features.length });
  for (const feature of features) {
    runtime.publish({
      kind: 'sdsl.FeatureSpec',
      payload: feature,
      meta: {
        factStore: {
          store: 'sdsl', op: 'assert', kind: feature.label,
          ids: [`${feature.modelId}.${feature.id}`],
        },
      },
    });
  }
  const context = runtime.toContext({
    schema: { id, name: title, description: 'Declared model features' },
    maxFacts: features.length,
  });
  // The generic trace has no notion of required fields. Keep its fact IDs.
  context.schema.requiredFields = [];
  context.schema.optionalFields = [];
  context.facts.forEach((fact, index) => {
    const key = features[index].required ? 'requiredFields' : 'optionalFields';
    context.schema[key].push(fact.id);
  });
  return context;
}
