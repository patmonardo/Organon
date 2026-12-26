import { existsSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { installSources, requireApplicationSource, write } from './files';
import { generateRuntime } from './runtime';
import { IdeaSchema, type Idea } from '../../sdsl/idea';
import { applicationSources } from '../template/application';
import { literal, pluginPage, recordSources, relationSources, specializedSources } from '../template/typescript';
import { prismaSchema } from '../prisma';
import type { PluginRegistry } from '../../sdsl/plugin-api';
import { pluginApiSource } from '../plugin-api';

type GenerationOptions = { runtime?: boolean; api?: PluginRegistry };

export function componentSources(input: Idea, { runtime = false, api }: GenerationOptions = {}) {
  const { id, name, components } = IdeaSchema.parse(input);
  const navigation = components.map(c => ({
    id: c.id, kind: c.kind, name: c.kind === 'record' ? c.record.title : c.name, href: c.route,
    section: c.kind === 'specialized' ? c.section : undefined,
    components: c.kind === 'relation' ? undefined : c.components?.map(child => ({
      ...child, href: c.route + '/' + child.id,
    })),
  }));
  const files: Record<string, string> = {
    'app/components.ts': `export const application = ${literal({ id, name, components: navigation })} as const;\n`,
  };
  if (api) {
    const ids = new Set(components.map(c => c.id));
    for (const id of ids) {
      if (!Object.prototype.hasOwnProperty.call(api, id)) throw new Error('Missing Plugin API for ' + id);
    }
    for (const id of Object.keys(api)) {
      if (!ids.has(id)) throw new Error('Uninstalled Plugin API for ' + id);
    }
    files['app/api.generated.ts'] = pluginApiSource(api);
  }
  const records = components.flatMap(c =>
    c.kind === 'record' && 'provider' in c.store ? [c.record] : []);
  if (records.length) {
    files['prisma/schema.prisma'] = prismaSchema({
      id, title: name, classification: { genus: 'repository', species: id },
      models: records.flatMap(r => r.models),
      features: records.flatMap(r => r.features),
      plans: records.flatMap(r => r.plans),
    });
  }
  for (const component of components) {
    if (component.kind !== 'relation') for (const child of component.components ?? []) {
      if (api && Object.prototype.hasOwnProperty.call(api[component.id], child.id)) {
        throw new Error('Component and method share a Directory name: ' + component.id + '.' + child.id);
      }
      files[`app/(controller)${component.route}/${child.id}/page.ts`] =
        pluginPage(component.id, child.name, component.controller, child.id, runtime);
    }
    switch (component.kind) {
      case 'record': Object.assign(files, recordSources(component, runtime)); break;
      case 'relation': Object.assign(files, relationSources(component)); break;
      case 'specialized': Object.assign(files, specializedSources(component)); break;
    }
  }
  return files;
}

// Install the complete selection. Preflight all edits before touching the first file.
// Shell files and handwritten components stay outside the generated set.
export function installComponents(
  input: Idea, directory: string, options: boolean | (GenerationOptions & { check?: boolean }) = {},
) {
  const { check = false, runtime = false } = typeof options === 'boolean' ? { check: options } : options;
  if (runtime) generateRuntime(directory, { check: true });
  const root = resolve(directory);
  const files = componentSources(input, typeof options === 'boolean' ? {} : options);
  for (const component of input.components) {
    if (component.kind !== 'relation' && component.controller) {
      requireApplicationSource(root, `app/controller/${component.id}.ts`);
    }
    if (component.kind !== 'specialized') continue;
    requireApplicationSource(root, `app/model/${component.id}.ts`);
    requireApplicationSource(root, `app/graphics/${component.id}/index.tsx`);
    // Reject legacy files that would shadow these imports or duplicate the Next route.
    for (const path of [
      `app/view/${component.id}.tsx`, `app/controller/${component.id}.tsx`,
      `app/graphics/${component.id}.ts`, `app/graphics/${component.id}.tsx`,
      `app/(controller)${component.route}/page.tsx`, `app/(controller)${component.route}/route.ts`,
    ]) {
      if (existsSync(resolve(root, path))) throw new Error(`Conflicting Plugin source: ${path}`);
    }
  }
  return installSources(root, files, 'application', check);
}

// Scaffold once. The installed application owns its packaging and root layout from here on.
export function generateApplication(input: Idea, directory: string) {
  const root = resolve(directory);
  if (existsSync(root) && readdirSync(root).length) throw new Error('Scaffold needs an empty directory');
  const files = componentSources(input);
  if (input.components.some(c => c.kind === 'specialized')) {
    throw new Error('Install specialized Plugins after adding their Model and React sources to the Application');
  }
  if (input.components.some(c => c.kind === 'record' && c.controller)) {
    throw new Error('Install record Plugins with named Controllers after adding their Controller sources');
  }
  const shell = applicationSources(root, input.id);
  for (const [path, source] of Object.entries(shell)) write(root, path, source);
  return [...Object.keys(shell), ...installSources(root, files, 'application', false)];
}
