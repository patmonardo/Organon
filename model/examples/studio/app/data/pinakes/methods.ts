import type { PluginRegistry } from '@sdk/sdsl/plugin-api';
import { operations } from '../../../plugin-api';
import { summaries } from '../../model/code-map';
import { collectionContracts, runtimeContracts } from '../../model/runtime-contract';
import { directoryEntries } from './entries';
import { widgetLinks } from './widgets';
import { registry } from './index';

const { entries, root } = directoryEntries(registry);
const declarations: PluginRegistry = operations;

// Resolve the Directory path, API identity and Kernel contracts independently.
// A Plugin may have several methods with the same source, or no Kernel calls.
export const methods = [...entries.values()].flatMap(entry => {
  if (entry.label !== 'Method') return [];
  const { plugin, method, path } = entry;
  const models = runtimeContracts.filter(c => c.methods.includes(method.id)).map(c => c.model);
  return [{
    ...method, path, plugin: plugin.id, title: plugin.name, href: plugin.href, models,
    direct: collectionContracts.some(c => c.methods.includes(method.id)),
  }];
});
export type Method = typeof methods[number];

export const examples = methods.filter(m => m.direct).map(({ id, title }) => ({ id, title }));

export function methodCatalog() {
  return {
    root: { name: root.name, path: root.path },
    plugins: [...entries.values()].flatMap(entry => {
      if (entry.label !== 'Plugin') return [];
      const { id, name, kind, href } = entry.plugin;
      const section = 'section' in entry.plugin ? entry.plugin.section : 'Examples';
      return [{ id, name, kind, href, path: entry.path, section, description: summaries[id] }];
    }),
    methods: methods.map(method => {
      const { example } = declarations[method.plugin][method.name];
      return { ...method, widgets: widgetLinks(method.id), example: JSON.stringify(example, null, 2) };
    }),
  };
}

// Only a registered DirectCollect example can be run from Monitor. The
// browser supplies a method id, never the payload or a dispatch target.
export function frameExample(id: unknown) {
  const method = methods.find(m => m.direct && m.id === id);
  if (method) return declarations[method.plugin][method.name].example;
}
