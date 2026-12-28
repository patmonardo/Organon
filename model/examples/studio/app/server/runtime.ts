import { bootstrap, topics } from '../data/directory/code-map';
import { methods } from '../data/directory/methods';
import { runtimeContract } from '../data/directory/runtime-contract';
import { applications } from './applications';
import { frameTransport } from './frame-port';
import { locate, checkout } from './source';

export type SourceQuery = { file?: string; bookmarks?: string };

export async function sourcePage({ file, bookmarks }: SourceQuery, host: string | null) {
  const { local, repo } = await checkout(host);
  const saved = bookmarks === '1';
  const path = !saved && typeof file === 'string' ? file : '';
  const source = repo && path ? await repo.read(path) : null;
  return { paths: repo?.paths, file: path, source, saved, local };
}

export type MapQuery = { topic?: string; scope?: string; model?: string };

export async function codeMap(query: MapQuery, host: string | null) {
  const { local, repo } = await checkout(host);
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
  return { local, current, topics, groups, model, related: contract?.methods ?? current.methods, packages, selected, sections, available: !!repo, sources };
}

export type CodeMapModel = Awaited<ReturnType<typeof codeMap>>;
export type SourceModel = Awaited<ReturnType<typeof sourcePage>>;

// Query values select registered names only. Source locations are resolved
// from the same local checkout and anchors used by the Code map.
export async function runtimeOverview(method: unknown, host: string | null) {
  const selected = methods.find(m => m.id === (method ?? 'baseframe.collect'));
  const { local, repo } = await checkout(host);
  const files = Object.values(bootstrap);
  const sources = new Map(await Promise.all(files.map(async ({ file }) =>
    [file, await repo?.read(file) ?? null] as const)));
  const { file } = bootstrap.bindings;
  const line = selected && locate(sources.get(file) ?? null,
    `bindOperation(operations["${selected.plugin}"].${selected.name},`)?.line;
  return {
    host: local ? {
      transport: frameTransport(),
      residents: applications.host.inspect().map(({ id, name, state, running }) => ({ id, name, state, running })),
    } : null,
    selected, available: !!repo, binding: line ? { file, line } : null,
    steps: files.map(({ name, file, anchor }) => ({ name, file, line: locate(sources.get(file) ?? null, anchor)?.line })),
  };
}

export type RuntimeOverview = Awaited<ReturnType<typeof runtimeOverview>>;
