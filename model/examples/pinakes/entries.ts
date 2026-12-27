import { z } from 'zod';
import { ApplicationIdentitySchema, type ApplicationIdentity } from '../../src/sdsl/idea';

type Declaration = {
  id: string;
  name: string;
  components: readonly { id: string; name: string; href: string }[];
  methods: readonly { id: string; name: string }[];
};

type Entry<Plugin extends Declaration> = { path: string; name: string; id: string } & (
  | { label: 'Application'; parent: null }
  | { label: 'Plugin'; parent: string; plugin: Plugin }
  | { label: 'Component'; parent: string; plugin: Plugin; href: string; displayName: string }
  | { label: 'Method'; parent: string; plugin: Plugin; method: Plugin['methods'][number] }
);

// Components and methods have local names within a Plugin.
export function applicationEntries<Plugin extends Declaration>(
  application: ApplicationIdentity, registry: readonly Plugin[],
) {
  const root: Entry<Plugin> = {
    path: '/' + application.id, name: application.name, id: application.id, label: 'Application', parent: null,
  };
  const entries = new Map<string, Entry<Plugin>>([[root.path, root]]);
  function add(entry: Entry<Plugin>) {
    if (entries.has(entry.path)) throw new Error('Duplicate Directory path ' + entry.path);
    entries.set(entry.path, entry);
  }
  for (const plugin of registry) {
    const path = root.path + '/' + plugin.id;
    add({ path, name: plugin.name, id: plugin.id, label: 'Plugin', parent: root.path, plugin });
    for (const child of plugin.components) {
      add({ path: path + '/' + child.id, name: child.id, id: plugin.id + '.' + child.id,
        label: 'Component', parent: path, plugin, href: child.href, displayName: child.name });
    }
    for (const method of plugin.methods) {
      add({ path: path + '/' + method.name, name: method.name, id: method.id, label: 'Method',
        parent: path, plugin, method });
    }
  }
  return { root, entries };
}

// Read only the public navigation declarations emitted by the Application generator.
const component = z.object({
  id: ApplicationIdentitySchema.shape.id, name: z.string().min(1), href: z.string().startsWith('/'),
});
const manifest = ApplicationIdentitySchema.extend({
  methods: z.array(z.object({ id: ApplicationIdentitySchema.shape.id, name: z.string().min(1) })).default([]),
  components: z.array(component.extend({ components: z.array(component).optional() })),
});

export function directoryFromApplications(inputs: readonly unknown[]) {
  const nodes: { id: string; key: string; label: string; name: string; parent: string | null }[] = [];
  const applications = new Set<string>();
  for (const input of inputs) {
    const app = manifest.parse(input);
    if (applications.has(app.id)) throw new Error('Duplicate Application ' + app.id);
    applications.add(app.id);
    const plugins = app.components.map(plugin => ({
      ...plugin, components: plugin.components ?? [], methods: [],
    }));
    const { root, entries } = applicationEntries(app, plugins);
    for (const entry of entries.values()) {
      const name = entry.label === 'Component' ? entry.displayName : entry.name;
      nodes.push({ id: entry.path, key: entry.id, label: entry.label, name, parent: entry.parent });
    }
    for (const method of app.methods) {
      const id = root.path + '/' + method.id;
      if (nodes.some(node => node.id === id)) throw new Error('Duplicate Directory path ' + id);
      nodes.push({ id, key: app.id + '.' + method.id, name: method.name, label: 'Method', parent: root.path });
    }
  }
  return { nodes };
}
