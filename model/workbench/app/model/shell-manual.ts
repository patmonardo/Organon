import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { z } from 'zod';
import { gqlComponent } from '@organon/model/sdsl/analytics-gql';
import { ShellComponentSchema } from '@organon/model/sdsl/shell-component';
import { referralStudy } from './referral-study';
import { requestSchema } from '@data/schema/algorithms';

const name = z.string().regex(/^[a-z][a-z0-9_.]*$/);
const registry = z.array(ShellComponentSchema).min(1).refine(
  rows => new Set(rows.map(row => row.name)).size === rows.length, 'Duplicate Shell Component',
);
const choice = z.object({ name, title: z.string().min(1) });
const pairs = z.array(z.object({
  question: z.string().min(1), choices: z.tuple([choice, choice]),
}));
const workflows = z.array(z.object({
  id: z.enum(['cluster', 'referrals', 'classify', 'documents', 'gql']),
  title: z.string(), input: z.string(), output: z.string(),
  calls: z.array(z.object({
    name, purpose: z.string(), mode: name, settings: z.record(z.string(), z.json()),
    options: z.record(z.string(), z.string()),
  })).min(1),
})).min(1);

const root = join(process.cwd(), '../../gds');
const rows = registry.parse(JSON.parse(readFileSync(
  join(root, 'fixtures.old/collections/shell/shell_components.json'), 'utf8',
)));
const guides = workflows.parse(JSON.parse(readFileSync(
  join(root, 'Doctrine/DATASET/shell.json'), 'utf8',
))).map(guide => ({
  ...guide,
  command: guide.id === 'referrals' ? null : 'bash gds/Doctrine/workbench.sh run ' + guide.id,
  href: guide.id === 'referrals' ? '/automation?pipeline=referrals' : guide.calls[0].name === gqlComponent ? '/analytics/gql' : null,
}));

const index = z.record(name, z.string().min(1)).parse(JSON.parse(readFileSync(
  join(root, 'Doctrine/DATASET/shell-index.json'), 'utf8',
)));
for (const { calls } of guides) {
  for (const call of calls) {
    const component = rows.find(c => c.name === call.name);
    if (!component?.modes.includes(call.mode) ||
        Object.keys(call.settings).length !== Object.keys(call.options).length ||
        Object.keys(call.settings).some(key => !Object.hasOwn(call.options, key))) {
      throw new Error('Review Shell manual entry for ' + call.name);
    }
    index[call.name] = call.purpose;
  }
}
// Doctrine supplies comparisons. Both sides must resolve to registered Components.
const comparisons = pairs.parse(JSON.parse(readFileSync(
  join(root, 'Doctrine/DATASET/shell-pairs.json'), 'utf8',
)));
for (const { choices } of comparisons) {
  if (choices[0].name === choices[1].name || choices.some(item => !rows.some(row => row.name === item.name))) {
    throw new Error('Review Shell comparison for ' + choices.map(c => c.name).join(', '));
  }
}
const components = rows.map(row => {
  if (!index[row.name]) throw new Error('Missing Shell description for ' + row.name);
  return {
    ...row, purpose: index[row.name],
    comparisons: comparisons.filter(pair => pair.choices.some(item => item.name === row.name)),
  };
});

export const shellManual = { components, guides, referralStudy: referralStudy(root, referralPipeline()) };
export type ShellManual = typeof shellManual;

// Only the referral guide has a matching Dashboard graph and recording.
export function referralPipeline() {
  const guide = guides.find(g => g.id === 'referrals');
  return requestSchema.shape.steps.parse(guide?.calls.map(({ name, mode, settings }) =>
    ({ name, mode, settings: JSON.stringify(settings, null, 2) })));
}
