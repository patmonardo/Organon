import { z } from 'zod';
import type { DirectoryNode } from './schema';
import { ApplicationIdentitySchema, type ApplicationIdentity } from '../../src/sdsl/idea';

type Declaration = {
  id: string;
  name: string;
  components: readonly { id: string; name: string; href: string }[];
  methods: readonly { id: string; name: string }[];
};

// Applications share a branch. The Directory exists even with no applications.
export const root = { path: '/', name: 'Directory', id: '/', label: 'Directory', parent: null } as const;
const applications = {
  path: '/applications', name: 'Applications', id: 'applications', label: 'Directory', parent: root.path,
} as const;

type Entry<Plugin extends Declaration> = { path: string; name: string; id: string } & (
  | { label: 'Directory'; parent: string | null }
  | { label: 'Application'; parent: string }
  | { label: 'Plugin'; parent: string; plugin: Plugin }
  | { label: 'Component'; parent: string; plugin: Plugin; href: string; displayName: string }
  | { label: 'Method'; parent: string; plugin: Plugin; method: Plugin['methods'][number] }
);

// Components and methods have local names within a Plugin.
export function applicationEntries<Plugin extends Declaration>(
  application: ApplicationIdentity, registry: readonly Plugin[],
) {
  const app: Entry<Plugin> = {
    path: applications.path + '/' + application.id, name: application.name, id: application.id,
    label: 'Application', parent: applications.path,
  };
  const entries = new Map<string, Entry<Plugin>>([
    [root.path, root], [applications.path, applications], [app.path, app],
  ]);
  function add(entry: Entry<Plugin>) {
    if (entries.has(entry.path)) throw new Error('Duplicate Directory path ' + entry.path);
    entries.set(entry.path, entry);
  }
  for (const plugin of registry) {
    const path = app.path + '/' + plugin.id;
    add({ path, name: plugin.name, id: plugin.id, label: 'Plugin', parent: app.path, plugin });
    for (const child of plugin.components) {
      add({ path: path + '/' + child.id, name: child.id, id: plugin.id + '.' + child.id,
        label: 'Component', parent: path, plugin, href: child.href, displayName: child.name });
    }
    for (const method of plugin.methods) {
      add({ path: path + '/' + method.name, name: method.name, id: method.id, label: 'Method',
        parent: path, plugin, method });
    }
  }
  return { root, app, entries };
}

// Accept a plain Application with methods or the generated navigation declarations.
const component = z.object({
  id: ApplicationIdentitySchema.shape.id, name: z.string().min(1), href: z.string().startsWith('/'),
});
const manifest = ApplicationIdentitySchema.extend({
  requires: z.array(z.string().startsWith('/')).refine(paths => new Set(paths).size === paths.length,
    'Duplicate required interface').default([]),
  methods: z.array(z.strictObject({ id: ApplicationIdentitySchema.shape.id, name: z.string().min(1) })).default([]),
  components: z.array(component.extend({ components: z.array(component).optional() })).default([]),
});

export const applicationsBranch: DirectoryNode = {
  id: applications.path, key: applications.id, name: applications.name, label: applications.label, parent: root.path,
};

// Project only declaration data. Generated navigation can coexist with plain methods.
export function describeApplication(input: unknown) {
  const declaration = manifest.parse(input);
  const plugins = declaration.components.map(plugin => ({
    ...plugin, components: plugin.components ?? [], methods: [],
  }));
  const { app, entries } = applicationEntries(declaration, plugins);
  const nodes: DirectoryNode[] = [];
  for (const entry of entries.values()) {
    if (entry.label === 'Directory') continue;
    const name = entry.label === 'Component' ? entry.displayName : entry.name;
    nodes.push({ id: entry.path, key: entry.id, label: entry.label, name, parent: entry.parent });
  }
  const paths = new Set(entries.keys());
  for (const method of declaration.methods) {
    const id = app.path + '/' + method.id;
    if (paths.has(id)) throw new Error('Duplicate Directory path ' + id);
    paths.add(id);
    nodes.push({ id, key: app.id + '.' + method.id, name: method.name, label: 'Method', parent: app.path });
  }
  return { declaration, nodes };
}
