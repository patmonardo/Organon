import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { z } from 'zod';
import { requestSchema } from '@data/schema/algorithms';

const name = z.string().regex(/^[a-z][a-z0-9_.]*$/);
const registry = z.array(z.object({
  name, kind: z.enum(['algorithm', 'pipeline']),
  intension: z.enum(['synthetic', 'analytic']).nullable(),
  modes: z.array(name).min(1),
})).min(1);
const workflows = z.array(z.object({
  id: z.enum(['cluster', 'referrals', 'classify', 'oculus']),
  title: z.string(), input: z.string(), output: z.string(),
  calls: z.array(z.object({
    name, purpose: z.string(), mode: name, settings: z.record(z.string(), z.json()),
    options: z.record(z.string(), z.string()),
  })).min(1),
})).min(1);

const root = join(process.cwd(), '../../gds');
const rows = registry.parse(JSON.parse(readFileSync(
  join(root, 'fixtures/collections/shell/shell_components.json'), 'utf8',
)));
const guides = workflows.parse(JSON.parse(readFileSync(
  join(root, 'Doctrine/DATASET/shell.json'), 'utf8',
))).map(guide => ({
  ...guide,
  command: guide.id === 'referrals' ? null : 'bash gds/Doctrine/workbench.sh run ' + guide.id,
  href: guide.id === 'referrals' ? '/algorithms?pipeline=referrals' : null,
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
const components = rows.map(row => {
  if (!index[row.name]) throw new Error('Missing Shell description for ' + row.name);
  return { ...row, purpose: index[row.name] };
});

export const shellManual = { components, guides };
export type ShellManual = typeof shellManual;

// Only the referral guide has a matching Dashboard graph and recording.
export function referralPipeline() {
  const guide = guides.find(g => g.id === 'referrals');
  return requestSchema.shape.steps.parse(guide?.calls.map(({ name, mode, settings }) =>
    ({ name, mode, settings: JSON.stringify(settings, null, 2) })));
}
