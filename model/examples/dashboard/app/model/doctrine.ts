import { readFileSync } from 'node:fs';
import { join } from 'node:path';

// A curated reading for each page. The two static pages resolve these paths
// at build time. No browser input selects a file or runs an example.
const topics = {
  forms: {
    reference: 'form/pureform.md',
    example: 'form_pureform_shell_dispatch',
    fixture: 'collections/form/form_pureform_shell_dispatch/03-dispatch-summary.txt',
    title: 'Follow a Form into the Shell',
    exercise: 'In the PageRank example, find the Morph pattern and the projected Feature. Expand Operation receipts to see where the Form handed the work to the Shell.',
    related: '/jobs',
    link: 'Inspect live jobs',
  },
  jobs: {
    reference: 'shell/program-features.md',
    example: 'taskframe_runtime_lifecycle',
    fixture: 'task/workbench/taskframe_runtime_lifecycle/00-runtime-lifecycle.txt',
    title: 'Compare three task outcomes',
    exercise: 'Compare the GDSL plan with the ledger. A planned call can be canceled before the Shell starts it. Which calls actually reached an outcome?',
    related: '/forms',
    link: 'Inspect a Form evaluation',
  },
};

export function doctrineReading(page: keyof typeof topics) {
  const topic = topics[page];
  const root = join(process.cwd(), '../../../gds');
  const reference = readFileSync(join(root, 'Doctrine/REFERENCES', topic.reference), 'utf8');
  const [heading, introduction] = reference.trim().split(/\r?\n\s*\r?\n/);
  return {
    ...topic,
    heading: heading.replace(/^# /, ''),
    introduction,
    evidence: readFileSync(join(root, 'fixtures', topic.fixture), 'utf8').trim(),
  };
}
