import { maxInlineHops, type Program } from '@sdk/sdsl/baseframe';

export function Guide({ graph }: { graph: Program }) {
  const fields = (columns: Program['nodes']) => columns.map(c => c.name).join(', ');
  const values = (columns: Program['nodes'], name: string) =>
    [...new Set(columns.find(c => c.name === name)?.values.map(String))].join(', ');
  return <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-700">
    <summary className="cursor-pointer font-semibold">Graph fields and GQL syntax</summary>
    <div className="mt-3 space-y-2 leading-6">
      <p>Node labels · <code>{values(graph.nodes, 'label')}</code><br />Fields · <code>{fields(graph.nodes)}</code></p>
      <p>Link types · <code>{values(graph.links, 'kind')}</code><br />Fields · <code>{fields(graph.links)}</code></p>
      <p>Use one MATCH with named Nodes and directed Links. Filter any Node by label, exact id or property values.
        Separate multiple fields with commas to require all of them.
        A bare variable in RETURN gives its id. Use AS to name a column.</p>
      <p>WHERE compares a Node or Link property with another property or a literal.
        Use <code>{'=, <>'}</code> for equality and inequality, or <code>{'<, <=, >, >='}</code> for numbers.
        Join up to eight comparisons with AND. Two nulls compare equal. Numeric ordering skips nulls.</p>
      <pre className="overflow-auto rounded bg-slate-50 p-3 text-xs">{'MATCH (n)\nWHERE n.id <> ""\nRETURN n.id AS id'}</pre>
      <p>RETURN DISTINCT groups equal projected rows. ORDER BY sorts by one or more keys, ascending by default.
        After DISTINCT use a projected alias or property. LIMIT counts output rows. Select a collected row to inspect its paths.</p>
      <pre className="overflow-auto rounded bg-slate-50 p-3 text-xs">{'MATCH (n)\nRETURN DISTINCT n.label AS kind\nORDER BY kind DESC\nLIMIT 2'}</pre>
      <p>WITH groups paths by the properties outside <code>count()</code>. Give each column an alias with AS.
        Include at least one key and one count. RETURN every alias once and use aliases in ORDER BY.</p>
      <pre className="overflow-auto rounded bg-slate-50 p-3 text-xs">{'MATCH (n)\nWITH n.label AS kind, count(n.id) AS total\nRETURN kind, total'}</pre>
      <p>Use up to {maxInlineHops} directed hops. The Kernel checks for at most 1,000 candidate paths per hop
        after filtering the target Node and before checking Link reuse. Narrow a broad step by filtering either endpoint or the Link type.</p>
    </div>
  </details>;
}
