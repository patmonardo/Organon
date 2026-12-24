import { notation, parseScript, type Result } from '@sdk/sdsl/baseframe';
import type { Entries } from './entries';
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

function study(title: string, nodes: Node[], links: Link[], query: string, expected: Row[]) {
  const script = `// Pinakes · ${title}
const nodes = ${table(nodes)};
const links = ${table(links)};
const graph = knowledge_graph(nodes, links);
${query}`;
  const program = parseScript(script);
  const fields = program.returns.map(p => p.alias);
  // Compare the complete multiset, including repeated calls, independent of traversal order.
  function keys(rows: Result['table']['rows']) {
    return rows.map(row => JSON.stringify(fields.map(field => row[field]))).sort();
  }
  function verify(rows: Result['table']['rows']) {
    const actual = keys(rows);
    if (actual.length !== expected.length || keys(expected).some((key, i) => key !== actual[i])) {
      throw new Error('BaseFrame returned different Directory paths.');
    }
  }
  return { script, program, gql: notation(program), expected, verify };
}

// Browse one level at a time. At a method, follow the same relation back to its owner.
export function entryStudy({ entries }: Entries, path: string) {
  const selected = entries.get(path);
  if (!selected) throw new Error('Unknown Directory path ' + path);
  const all = [...entries.values()];
  const nodes = all.map(e => ({ id: e.path, label: e.label, name: e.name, key: e.id }));
  const links = all.flatMap(e => e.parent ? [{
    id: 'contains:' + e.path, source: e.parent, target: e.path, kind: 'CONTAINS',
  }] : []);
  const leaf = selected.label === 'Method';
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
  // Only project the capabilities under investigation. Two-hop BF programs admit 31 Links.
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
