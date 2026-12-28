import type { ApplicationIdentity } from './idea';

type Declaration = {
  id: string;
  name: string;
  components: readonly { id: string; name: string; href: string }[];
  methods: readonly { id: string; name: string }[];
};

// Applications share a branch. The Directory exists even with no applications.
const root = { path: '/', name: 'Directory', id: '/', label: 'Directory', parent: null } as const;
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
