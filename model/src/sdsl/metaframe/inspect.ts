import { Idea, type Feature, type Program, type Result } from './functions';

function operands({ expr }: Feature) {
  if ('len_chars' in expr) return [expr.len_chars];
  if ('set_op' in expr) return [...new Set([expr.left, expr.right])];
  return [expr.column];
}

// Read the proposal in declaration order. A missing source is still a
// proposal. Only a Kernel response supplies an admission or refusal.
export function inspect({ columns, model, features, plan }: Program, result?: Result) {
  const source = new Set(columns.map(c => c.name));
  const consumers = new Map<string, string[]>();
  const entries = features.map(feature => {
    const inputs = operands(feature).map(name => {
      const users = consumers.get(name);
      users?.push(feature.name);
      return { name, kind: users ? 'feature' : source.has(name) ? 'column' : 'missing' } as const;
    });
    const usedBy: string[] = [];
    consumers.set(feature.name, usedBy);
    const name = feature.name;
    const uses: ('filter' | 'projection' | 'image')[] = [];
    if (plan.select_where === name) uses.push('filter');
    if (plan.project.includes(name)) uses.push('projection');
    if (plan.image && [plan.image.input, plan.image.output, ...plan.image.predicates].includes(name)) {
      uses.push('image');
    }
    const refusal = result?.refused.find(r => r.feature === name);
    const status = refusal ? 'refused' : result?.admitted.includes(name) ? 'admitted' : 'proposed';
    return { feature, inputs, usedBy, uses, status, refusal } as const;
  });

  // A Plan can depend on a Feature through several intermediate Features.
  const required = new Set<string>();
  for (const entry of [...entries].reverse()) {
    if (entry.uses.length || entry.usedBy.some(name => required.has(name))) required.add(entry.feature.name);
  }
  if (result) {
    const remaining = new Set(consumers.keys());
    for (const key of [...result.admitted, ...result.refused.map(r => r.feature)]) {
      if (!remaining.delete(key)) throw new Error('Unexpected admission record for ' + key);
    }
    if (remaining.size) throw new Error('Incomplete MetaFrame admission record');
    const blocked = result.refused.find(r => required.has(r.feature));
    if (blocked) throw new Error('Plan used a refused Feature: ' + blocked.feature);
  }
  return { idea: Idea, model, plan, features: entries.map(entry => ({
    ...entry, requiredByPlan: required.has(entry.feature.name),
  })) };
}
