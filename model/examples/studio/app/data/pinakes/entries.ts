import { application } from '../../components';
import type { Registry } from './index';

type Plugin = Registry[number];
type Entry = { path: string; name: string; id: string } & (
  | { label: 'Application'; parent: null }
  | { label: 'Plugin'; parent: string; plugin: Plugin }
  | { label: 'Component'; parent: string; plugin: Plugin; href: string }
  | { label: 'Method'; parent: string; plugin: Plugin; method: Plugin['methods'][number] }
);

// Components and methods have local names within a Plugin.
export function directoryEntries(registry: Registry) {
  const root: Entry = {
    path: '/' + application.id, name: application.name, id: application.id, label: 'Application', parent: null,
  };
  const entries = new Map<string, Entry>([[root.path, root]]);
  function add(entry: Entry) {
    if (entries.has(entry.path)) throw new Error('Duplicate Directory path ' + entry.path);
    entries.set(entry.path, entry);
  }
  for (const plugin of registry) {
    const path = root.path + '/' + plugin.id;
    add({ path, name: plugin.name, id: plugin.id, label: 'Plugin', parent: root.path, plugin });
    for (const child of plugin.components) {
      add({ path: path + '/' + child.id, name: child.id, id: plugin.id + '.' + child.id,
        label: 'Component', parent: path, plugin, href: child.href });
    }
    for (const method of plugin.methods) {
      add({ path: path + '/' + method.name, name: method.name, id: method.id, label: 'Method',
        parent: path, plugin, method });
    }
  }
  return { root, entries };
}

export type Entries = ReturnType<typeof directoryEntries>;

export function methodHref(id: string) {
  return '/catalog?view=pinakes&method=' + encodeURIComponent(id);
}

export function entryHref(path: string) {
  return '/baseframe?study=directory&entry=' + encodeURIComponent(path);
}

export function runtimeHref(method: string) {
  return '/runtime?method=' + encodeURIComponent(method);
}
