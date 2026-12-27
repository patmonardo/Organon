import { notation, parseScript, pathsForRow, type Result } from '@sdk/sdsl/baseframe';
import { directoryEntries, type Entries } from './entries';
import type { Registry } from './index';
import type { compare } from './coverage';

// Emit the same BF script that can be opened in Studio's existing BaseFrame editor.
type Node = { id: string; label: string; name: string };
type Link = { id: string; source: string; target: string; kind: string };
type Row = Record<string, string>;

function table(rows: Row[]) {
  if (!rows.length) throw new Error('An inline BaseFrame table needs at least one row.');
  return 'tbl_def({\n' + Object.keys(rows[0]).map(key =>
    '  ' + key + ': str(' + JSON.stringify(rows.map(row => row[key])) + '),').join('\n') + '\n})';
}

export type DirectoryStudy = ReturnType<typeof study>;

function study<T extends Record<string, string | number>>(title: string, nodes: Node[], links: Link[], query: string, expected: T[],
  checkPaths?: (result: Result) => void) {
  const script = `// Organon Catalog · ${title}
const nodes = ${table(nodes)};
const links = ${table(links)};
const graph = knowledge_graph(nodes, links);
${query}`;
  const program = parseScript(script);
  const fields = program.returns.map(p => p.alias);
  // Only an explicit ordering makes the position part of the expected result.
  function keys(rows: Result['table']['rows']) {
    const keys = rows.map(row => JSON.stringify(fields.map(field => row[field])));
    return program.orderBy ? keys : keys.sort();
  }
  function verify(rows: Result['table']['rows']) {
    const actual = keys(rows);
    if (actual.length !== expected.length || keys(expected).some((key, i) => key !== actual[i])) {
      throw new Error('BaseFrame returned different Directory paths.');
    }
  }
  function verifyResult(result: Result) {
    verify(result.table.rows);
    checkPaths?.(result);
  }
  return { script, program, gql: notation(program), expected, verify, verifyResult };
}

function entryGraph({ entries }: Entries) {
  const all = [...entries.values()];
  const nodes = all.map(e => ({ id: e.path, label: e.label, name: e.name, key: e.id }));
  const links = all.flatMap(e => e.parent ? [{
    id: 'contains:' + e.path, source: e.parent, target: e.path, kind: 'CONTAINS',
  }] : []);
  return { all, nodes, links };
}

// Derive the expected pairs from declarations independently of GQL traversal.
export function sharedMethods(registry: Registry) {
  const base = registry.find(p => p.id === 'baseframe');
  if (!base) throw new Error('The shared methods study requires BaseFrame');
  const names = new Set(base.methods.map(m => m.name));
  return registry.filter(p => p.id !== base.id).flatMap(p =>
    p.methods.filter(m => names.has(m.name)).map(m => ({ id: m.id, plugin: p.name, method: m.name })));
}

export function sharedMethodsStudy(registry: Registry, view: 'shared' | 'distinct' | 'counts' = 'shared') {
  const tree = directoryEntries(registry);
  const { nodes, links } = entryGraph(tree);
  const expected = sharedMethods(registry).map(({ plugin, method }) => ({ plugin, method }));
  const shared = `const path = matching(node("a").with_label("Method"), [
  incoming("r", node("p").with_label("Plugin").with_property("key", "baseframe")).with_type("CONTAINS"),
  incoming("u", node("s").with_label("Application")).with_type("CONTAINS"),
  outgoing("v", node("q").with_label("Plugin")).with_type("CONTAINS"),
  outgoing("t", node("b").with_label("Method")).with_type("CONTAINS"),
]);
const shared = gql_where(path, gql_col("a", "name").eq(gql_col("b", "name")));`;
  if (view !== 'shared') {
    const plugins = [...new Set(expected.map(row => row.plugin))].sort();
    const methods = (plugin: string) => expected.filter(row => row.plugin === plugin).map(row => row.method).sort();
    function checkPaths(result: Result) {
      result.table.rows.forEach((row, i) => {
        const names = methods(String(row.plugin));
        const actual = pathsForRow(result, i).map(ids => tree.entries.get(ids.b)?.name).sort();
        if (names.length !== actual.length || names.some((m, j) => m !== actual[j])) {
          throw new Error('Incorrect contributing methods for ' + row.plugin);
        }
      });
    }
    if (view === 'counts') {
      const counts = plugins.map(plugin => ({ plugin, methods: methods(plugin).length }))
        .sort((a, b) => b.methods - a.methods);
      return study('Method counts', nodes, links, `${shared}
const counts = gql_return(graph, shared,
  gql_col("q", "name").alias("plugin"),
  gql_col("b", "id").count().alias("methods"),
);
order_by(counts, desc("methods"), asc("plugin"));`, counts, checkPaths);
    }
    return study('Distinct Plugins', nodes, links, `${shared}
const plugins = gql_return_distinct(graph, shared, gql_col("q", "name").alias("plugin"));
const ordered = order_by(plugins, asc("plugin"));
limit(ordered, 3);`, plugins.slice(0, 3).map(plugin => ({ plugin })), checkPaths);
  }
  return study('Shared methods', nodes, links, `${shared}
gql_return(graph, shared,
  gql_col("q", "name").alias("plugin"),
  gql_col("b", "name").alias("method"),
);`, expected);
}

// Browse one level at a time. At a method, follow the same relation back to its owner.
export function entryStudy(tree: Entries, path: string) {
  const { entries } = tree;
  const selected = entries.get(path);
  if (!selected) throw new Error('Unknown Directory path ' + path);
  const { all, nodes, links } = entryGraph(tree);
  const leaf = selected.label === 'Method' || selected.label === 'Component';
  const matches = leaf ? [entries.get(selected.parent)!] : all.filter(e => e.parent === path);
  const expected = matches.map(e => ({ entry: e.id, path: e.path }));
  return study('Directory entries', nodes, links, `const path = matching(node("here").with_identity(${JSON.stringify(path)}), [
  ${leaf ? 'incoming' : 'outgoing'}("r", node("e")).with_type("CONTAINS"),
]);
gql_return(graph, path,
  gql_col("e", "key").alias("entry"),
  gql_col("e", "id").alias("path"),
);`, expected);
}

export function registrationStudy(registry: Registry) {
  const nodes: Node[] = [];
  const links: Link[] = [];
  const expected: Row[] = [];
  for (const plugin of registry) {
    nodes.push({ id: plugin.id, label: 'Plugin', name: plugin.name });
    for (const method of plugin.methods) {
      nodes.push({ id: method.id, label: 'Method', name: method.id });
      links.push({ id: 'provides:' + method.id, source: plugin.id, target: method.id, kind: 'PROVIDES' });
      expected.push({ plugin: plugin.id, method: method.id });
    }
  }
  return study('Studio Registry', nodes, links, `const path = matching(node("p").with_label("Plugin"), [
  outgoing("r", node("m").with_label("Method")).with_type("PROVIDES"),
]);
gql_return(graph, path,
  gql_col("p", "id").alias("plugin"),
  gql_col("m", "id").alias("method"),
);`, expected);
}

export function coverageStudy(directory: ReturnType<typeof compare>) {
  // Project just the capabilities required by these consumers.
  const nodes = new Map<string, Node>();
  const links: Link[] = [];
  const catalog = 'catalog:' + directory.catalog.source;
  nodes.set(catalog, { id: catalog, label: 'Catalog', name: directory.catalog.source });
  for (const { id, kind, name, consumer: source, capability } of directory.calls) {
    nodes.set(source, { id: source, label: kind, name });
    nodes.set(capability, { id: capability, label: 'Capability', name: capability });
    links.push({ id, source, target: capability, kind: 'REQUIRES' });
  }
  for (const entry of directory.catalog.entries) {
    if (entry.type !== 'operation') continue;
    for (const mode of new Set(entry.modes)) {
      const target = entry.name + '@' + mode;
      if (nodes.has(target) && target !== directory.without) {
        links.push({ id: 'lists:' + target, source: catalog, target, kind: 'LISTS' });
      }
    }
  }
  const expected = directory.calls.filter(r => r.listed).map(r => ({
    consumer: r.name, requirement: r.id, capability: r.capability,
  }));
  const title = 'Catalog source ' + directory.catalog.source +
    (directory.without ? ' · simulation without ' + directory.without : '');
  return study(title, [...nodes.values()], links, `const path = matching(node("c"), [
  outgoing("r", node("a").with_label("Capability")).with_type("REQUIRES"),
  incoming("l", node("k").with_label("Catalog")).with_type("LISTS"),
]);
gql_return(graph, path,
  gql_col("c", "name").alias("consumer"),
  gql_col("r", "id").alias("requirement"),
  gql_col("a", "name").alias("capability"),
);`, expected);
}
