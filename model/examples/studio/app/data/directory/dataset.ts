import { createHash } from 'node:crypto';
import { z } from 'zod';
import { directoryEntries, entryHref, methodHref } from './entries';
import { mvcSources } from './code-map';
import { registry } from './index';
import { widgets } from './widgets';
import { widgetHref } from './studio-links';

type Name = { id: string; label: string; key: string; detail: string; href: string };
type Relation = {
  id: string; kind: 'CONTAINS' | 'HANDLES' | 'RELATED' | 'LOCAL';
  source: string; target: string; declared: string; event: string;
};

// Directory paths distinguish e.g. a server action and a method with the same spelling.
// Never add either the browser's search text or a result of a previous run to the input.
export function studioDataset() {
  const { app, entries } = directoryEntries(registry);
  const nodes = new Map<string, Name>();
  const links: Relation[] = [];
  function connect(kind: Relation['kind'], source: string, target: string, declared: string, event = '') {
    links.push({ id: [kind, source, target, event].join(':'), kind, source, target, declared, event });
  }
  function add(node: Name, parent?: string) {
    if (nodes.has(node.id)) throw new Error('Duplicate Studio path ' + node.id);
    nodes.set(node.id, node);
    if (parent) {
      const owner = nodes.get(parent);
      if (!owner) throw new Error('Missing Directory owner ' + parent);
      const declared = node.label === 'Plugin' ? app.id
        : node.label === 'Directory' || node.label === 'Application' ? owner.key : node.key.split('.')[0];
      connect('CONTAINS', parent, node.id, declared);
    }
  }
  for (const entry of entries.values()) {
    const { path: id, label, id: key } = entry;
    switch (entry.label) {
      case 'Directory':
        add({ id, label, key, detail: entry.name, href: entryHref(id) }, entry.parent ?? undefined);
        break;
      case 'Application':
        add({ id, label, key, detail: entry.name, href: '/' }, entry.parent);
        break;
      case 'Plugin':
        add({ id, label, key, detail: entry.name, href: entry.plugin.href }, entry.parent);
        for (const { role, file } of mvcSources(entry.plugin.id)) {
          add({ id: id + '/mvc/' + role, label: 'MVC', key: key + '.' + role, detail: file,
            href: '/model?plugin=' + key }, id);
        }
        break;
      case 'Component':
        add({ id, label, key, detail: entry.name, href: entry.href }, entry.parent);
        break;
      case 'Method':
        add({ id, label, key, detail: entry.method.source + ' · ' + entry.method.description, href: methodHref(key) }, entry.parent);
    }
  }
  for (const widget of widgets) {
    const parent = app.path + '/' + widget.owner;
    const id = parent + '/widgets/' + widget.id;
    const key = widget.owner + '.' + widget.id;
    add({ id, label: 'Widget', key, detail: widget.name + ' · ' + widget.question,
      href: widgetHref({ widget: widget.id }) }, parent);
    for (const { target, event } of widget.controller) {
      if (target === 'local') {
        connect('LOCAL', id, id, key, event);
        continue;
      }
      const [owner, action] = target.split('.');
      const plugin = app.path + '/' + owner;
      const path = plugin + '/actions/' + action;
      if (!nodes.has(path)) add({ id: path, label: 'Action', key: target, detail: 'Server action',
        href: '/runtime/source?file=' + encodeURIComponent('model/examples/studio/app/(controller)/' + owner + '/actions.ts') }, plugin);
      connect('HANDLES', id, path, target, event);
    }
    for (const method of widget.related) {
      const path = app.path + '/' + method.replace('.', '/');
      if (nodes.get(path)?.label !== 'Method') throw new Error('Unknown Widget method ' + method);
      connect('RELATED', id, path, method);
    }
  }
  return { nodes: [...nodes.values()], links };
}

export type StudioDataset = ReturnType<typeof studioDataset>;
const reply = z.object({
  dataset: z.literal('pinakes'), nodes: z.int().positive(), artifacts: z.array(z.string()),
  stage: z.string().min(1), sentence: z.literal('all x.Agrees(x)'), all: z.boolean(), replayed: z.literal(true),
  saved: z.int().nonnegative().nullable(),
  rows: z.array(z.object({
    id: z.string(), source: z.string(), target: z.string(), document: z.string(), witness: z.string().min(1),
    resolved: z.string(), agrees: z.boolean(),
  })),
});

// Check identity and multiplicity by Link, independently of the GQL row order.
export function verifyDataset(graph: StudioDataset, value: unknown) {
  const result = reply.parse(value);
  const nodes = new Map(graph.nodes.map(n => [n.id, n]));
  const rows = new Map(result.rows.map(r => [r.id, r]));
  if (result.nodes !== nodes.size || result.rows.length !== graph.links.length || rows.size !== result.rows.length ||
    new Set(result.rows.map(r => r.document)).size !== rows.size || result.all !== result.rows.every(r => r.agrees) ||
    !['primary', 'links', 'bindings', 'resolution', 'judgment'].every(id => result.artifacts.includes(id))) {
    throw new Error('Incomplete Directory Dataset.');
  }
  const bindings = graph.links.map((link, index) => {
    const row = rows.get(link.id);
    const expected = nodes.get(link.kind === 'CONTAINS' ? link.source : link.target)?.key;
    // The Corpus hashes the two endpoints and the declaration in Rust field order.
    const { id, source, target, kind, declared, event } = link;
    const text = JSON.stringify([nodes.get(source), { id, source, target, kind, declared, event }, nodes.get(target)]);
    const witness = 'sha256:' + createHash('sha256').update(text).digest('hex');
    if (!row || row.document !== 'doc/' + index || row.witness !== witness || row.source !== link.source || row.target !== link.target || row.resolved !== expected ||
      row.agrees !== (link.declared === expected)) throw new Error('Inconsistent Directory binding ' + link.id);
    return { ...link, ...row };
  });
  return { ...result, rows: bindings, names: graph.nodes };
}
export type DirectoryDataset = ReturnType<typeof verifyDataset>;
