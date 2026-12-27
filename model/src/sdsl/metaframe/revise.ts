import { Program, type Feature, type Model, type Plan } from './schema';
import { inspect } from './inspect';

export type Edit =
  | { component: 'model'; model: Model }
  | { component: 'feature'; index: number; feature: Feature | null }
  | { component: 'plan'; plan: Plan };

// A Feature name binds later inputs and the Plan, never literal operands.
function rename(expr: Feature['expr'], ref: (name: string) => string): Feature['expr'] {
  if ('len_chars' in expr) return { len_chars: ref(expr.len_chars) };
  if ('set_op' in expr) return { ...expr, left: ref(expr.left), right: ref(expr.right) };
  return { ...expr, column: ref(expr.column) };
}

/** Return a validated proposal. Only a new collection can supply its admission record. */
export function revise(program: Program, edit: Edit): Program {
  if (edit.component === 'model') return Program.parse({ ...program, model: edit.model });
  if (edit.component === 'plan') return Program.parse({ ...program, plan: edit.plan });
  const { index, feature } = edit;
  const features = program.features.slice();
  const current = features[index];
  if (!Number.isInteger(index) || index < 0 || index > features.length) throw new Error('Unknown Feature');
  if (!feature) {
    if (!current) throw new Error('Unknown Feature');
    if (features.length === 1) throw new Error('Keep at least one Feature.');
    const { usedBy, uses } = inspect(program).features[index];
    const readers = uses.length ? [...usedBy, 'the Plan'] : usedBy;
    if (readers.length) throw new Error(current.name + ' is used by ' + readers.join(', ') + '.');
    features.splice(index, 1);
  } else {
    features[index] = feature;
  }
  let plan = program.plan;
  if (feature && current && feature.name !== current.name) {
    const ref = (name: string) => name === current.name ? feature.name : name;
    for (let i = index + 1; i < features.length; i++) {
      features[i] = { ...features[i], expr: rename(features[i].expr, ref) };
    }
    const image = plan.image;
    plan = {
      ...plan, project: plan.project.map(ref),
      ...(plan.select_where && { select_where: ref(plan.select_where) }),
      ...(image && { image: { ...image, input: ref(image.input), output: ref(image.output),
        predicates: image.predicates.map(ref) } }),
    };
  }
  return Program.parse({ ...program, features, plan });
}
