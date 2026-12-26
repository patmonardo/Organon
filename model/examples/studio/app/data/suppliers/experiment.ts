import type { FeatureModel, SmlApi } from '../../server/sml';
import type { Overview } from './locations';

type Arm = Pick<Overview, 'chart' | 'pairs'>;
type Check = NonNullable<Overview['comparison']>['check'];

// One observation per group. The Kernel receives only counts and ordinal node IDs.
export async function checkPartners(sml: SmlApi, state: Arm, city: Arm): Promise<Check> {
  const skip = (reason: string) => ({ ok: false as const, reason });
  if (!state.pairs.total) return skip('At least two located suppliers are needed.');
  const states = state.chart?.series ?? [];
  const sizes = [...states, ...(city.chart?.series ?? [])].map(group => group.value);
  if (sizes.length > 100) return skip('The SML count Model accepts at most 100 groups per run.');
  const model: FeatureModel = {
    kind: 'features', values: sizes, schema: { units: ['count'], sorts: [] },
    features: [{ name: 'partners', unit: 'count', left: 'value', right: -1 }],
  };

  try {
    const { preview, stage, jobId } = await sml.evaluate(model);
    const review = preview.task.modelReview;
    const feature = stage.result.columns.find(column => column.name === 'partners');
    if (!feature) return skip(stage.result.refusals[0]?.ground ?? 'The partners Feature was unavailable.');
    // Each pair has two endpoints. Reconstruct the count from the SML Feature.
    const partners = feature.values;
    const contributions = sizes.map((n, i) => n * partners[i] / 2);
    const sum = (ns: number[]) => ns.reduce((a, b) => a + b, 0);
    if (partners.some((value, i) => value !== sizes[i] - 1) ||
        sum(contributions.slice(0, states.length)) !== state.pairs.same ||
        sum(contributions.slice(states.length)) !== city.pairs.same) {
      return skip('The SML and Record calculations disagree. Review the group counts.');
    }
    return { ok: true, model: review.model, order: review.order, jobId,
      proposal: model, partners, stateGroups: states.length };
  } catch (error) {
    return skip(error instanceof Error ? error.message : 'SML verification unavailable.');
  }
}
