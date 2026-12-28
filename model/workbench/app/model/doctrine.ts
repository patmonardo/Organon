import { readFileSync } from 'node:fs';
import { join } from 'node:path';

// A curated reading for each page. The static pages resolve these paths
// at build time. No browser input selects a file or runs an example.
const observation = {
  exemplar: 'dataset/034-baseframe-gql.md',
  related: '/doctrine?example=dataset_bf_path_gql_surprisal#reading',
  link: 'Read Exemplar 034 in Doctrine',
};

const topics = {
  referrals: {
    ...observation,
    reference: 'shell/analytics-gql.md',
    command: 'bash gds/Doctrine/workbench.sh run gql',
    fixture: 'collections/shell/shell_oculus_gql.json',
    title: 'What counts as one observation?',
    exercise: 'Count the links pointing to Astra. Then follow the two analyses of “runs” in Exemplar 034. Why do we keep three links in the first case and count one Token in the second?',
  },
  baseframe: {
    reference: 'dataset/baseframe.md',
    ...observation,
    example: 'dataset_bf_path_gql_surprisal',
    fixture: 'collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json',
    title: 'Count Tokens and analyses',
    exercise: 'Select a walk and follow its two Links. How often does “runs” occur among the three Links? How often among the two Tokens? Now choose Unigram surprisal and find the two observations that give “sing” its score.',
  },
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

export function readLesson(root: string, path: string) {
  const text = readFileSync(join(root, 'Doctrine/EXEMPLARS', path), 'utf8').replaceAll('\r\n', '\n');
  const principle = text.match(/^## Principle\n+([\s\S]+?)\n\n/m)?.[1];
  if (!principle) throw new Error('Missing Principle in ' + path);
  return {
    path,
    text,
    title: text.split('\n')[0].replace(/^# /, ''),
    principle: principle.replaceAll('**', ''),
    queries: Array.from(text.matchAll(/^```gql\n([\s\S]*?)\n```$/gm), match => match[1]),
  };
}

export function doctrineReading(page: keyof typeof topics) {
  const topic = topics[page];
  const root = join(process.cwd(), '../../gds');
  const reference = readFileSync(join(root, 'Doctrine/REFERENCES', topic.reference), 'utf8');
  const [heading, introduction] = reference.trim().split(/\r?\n\s*\r?\n/);
  return {
    ...topic,
    lesson: 'exemplar' in topic ? readLesson(root, topic.exemplar) : undefined,
    heading: heading.replace(/^# /, ''),
    introduction: introduction.replaceAll('**', ''),
    evidence: readFileSync(join(root, 'fixtures.old', topic.fixture), 'utf8').trim(),
  };
}
