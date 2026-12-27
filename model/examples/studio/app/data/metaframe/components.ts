import { Component, Idea, type Program, type Result } from '@sdk/sdsl/metaframe/schema';

export const components = Object.values(Idea.logic);
export type ComponentName = Component['name'];

export function componentHref(name: ComponentName) {
  return '/metaframe?component=' + name;
}

export function componentEntries(entries: readonly unknown[]) {
  return entries.flatMap(row => {
    const entry = Component.safeParse(row);
    return entry.success ? [entry.data] : [];
  });
}

export function componentSummary(program: Program, result?: Result) {
  const { model, features, plan } = program;
  return {
    model: model.id + ('pos' in model ? ' · ' + model.pos : ''),
    feature: result ? result.admitted.length + ' admitted · ' + result.refused.length + ' refused'
      : features.length + ' proposed',
    plan: (plan.select_where ? 'Filter · ' : '') + plan.project.length + (plan.project.length === 1 ? ' column' : ' columns'),
  };
}

// Interpret the driver's declarations without inventing rows for a saved stage.
export const objects = {
  model: {
    title: 'Model',
    saved: 'The Model records its specification and Form, the seed it began with, evidence about the input, and the essence it carried forward.',
    inline: 'Declare a Model identifier and an optional part of speech. The reply reports the Feature decisions and resulting table.',
  },
  feature: {
    title: 'Feature',
    saved: 'Each proposal has a position, modality, requirement, subject, mark and decision. Refusals retain their grounds. Dependency links point to providers.',
    inline: 'Author expressions in MetaFrame. Oculus recovers executed expressions from the BaseFrame Path. A refused proposal keeps its record but has no executed expression.',
  },
  plan: {
    title: 'Plan',
    saved: 'The Plan keeps its optional name and ordered steps. Projection columns and subsort inferences have separate tables. A raw step keeps only its kind and cannot be replayed from that record.',
    inline: 'Choose a filter, projection and optional image. The authored and optimized plans in the result describe the Polars execution.',
  },
} satisfies Record<Component['name'], { title: string; saved: string; inline: string }>;
