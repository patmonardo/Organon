import { topics } from './code-map';
import { runtimeContract } from './runtime-contract';
import { locate, workspace } from './source';

type Workspace = Awaited<ReturnType<typeof workspace>> | null;
export type MapQuery = { topic?: string; scope?: string; model?: string };

export async function codeMap(query: MapQuery, repo: Workspace) {
  const groups = [...new Set(topics.map(t => t.group))];
  const contract = runtimeContract(query.model);
  const model = contract?.model;
  const topic = contract?.topic ?? (query.model ? 'evidence' : query.topic);
  const scope = query.scope;
  const current = topics.find(t => t.id === topic) ?? topics[0];
  const files = new Set(current.sections.flatMap(s => s.steps.map(step => step.file)));
  const packages = [...new Set([...files].map(path => path.split('/')[0]))];
  const selected = packages.find(name => name === scope);
  const sections = current.sections.map(s => ({
    ...s, steps: s.steps.filter(step => !selected || step.file.startsWith(selected + '/')),
  })).filter(s => s.steps.length);
  const filesByPath = new Map(await Promise.all([...files].map(async file => [file, await repo?.read(file) ?? null] as const)));
  const sources = new Map<string, ReturnType<typeof locate>>();
  for (const { steps } of sections) {
    for (const { file, anchor } of steps) sources.set(file + anchor, locate(filesByPath.get(file) ?? null, anchor));
  }
  return { current, topics, groups, model, packages, selected, sections, available: !!repo, sources };
}

export type CodeMapModel = Awaited<ReturnType<typeof codeMap>>;
export type SourceModel = { paths?: string[]; file: string; source: string | null; local: boolean; saved: boolean };
