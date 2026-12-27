import { useState } from 'react';
import { BookOpenIcon, ChevronDownIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';
import { maxInlineHops } from '@sdk/sdsl/baseframe';

const example = `const nodes = tbl_def({
  id: str(["t1", "t2", "m"]),
  label: str(["Token", "Token", "Lemma"]),
  form: str(["runs", "ran", "run"]),
});
const links = tbl_def({
  id: str(["a", "b", "c"]),
  source: str(["t1", "t1", "t2"]),
  target: str(["m", "m", "m"]),
  kind: str(["LEMMA", "LEMMA", "LEMMA"]),
});
const graph = knowledge_graph(nodes, links);

const path = matching(node("t"), [
  outgoing("r", node("m")).with_type("LEMMA"),
]);
const tokens = gql_where(path,
  gql_col("t", "label").eq("Token"),
);

const counts = gql_return(graph, tokens,
  gql_col("t", "form").alias("token"),
  gql_col("r", "id").count().alias("links"),
);
const ranked = order_by(counts, desc("links"));
limit(ranked, 2);`;

function Example() {
  const [feedback, report] = useState('');
  async function copy() {
    try { await navigator.clipboard.writeText(example); report('Copied'); }
    catch { report('Select the code to copy it manually.'); }
  }
  return <figure className="min-w-0 overflow-hidden rounded-xl bg-slate-950 text-slate-100">
    <figcaption className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-700 px-4 py-3">
      <span className="font-semibold">Count Links per Token</span>
      <button type="button" aria-label="Copy example" onClick={copy} className="flex items-center gap-1.5 text-xs font-medium text-teal-200 hover:text-white">
        <ClipboardDocumentIcon className="size-4" /><span role="status">{feedback || 'Copy example'}</span>
      </button>
    </figcaption>
    <pre className="overflow-x-auto p-4 text-xs leading-5"><code>
      {example.split(/("[^"]*"|\bconst\b|\b\w+(?=\())/).map((part, i) => i % 2 === 0 ? part :
        <span key={i} className={part === 'const' ? 'text-violet-300' : part.startsWith('"') ? 'text-teal-300' : 'text-sky-300'}>{part}</span>)}
    </code></pre>
    <p className="border-t border-slate-700 px-4 py-3 text-sm text-slate-300">
      <strong className="mr-3 text-slate-100">Result</strong><code>runs → 2</code><span className="mx-3 text-slate-500">·</span><code>ran → 1</code>
    </p>
  </figure>;
}

export function LanguageReference() {
  return <details className="group rounded-xl border border-slate-200 bg-white text-sm text-slate-600">
    <summary className="flex cursor-pointer list-none items-center gap-2 px-4 py-3 font-semibold text-slate-900 hover:text-blue-700">
      <BookOpenIcon className="size-5 text-blue-700" />BF language reference
      <ChevronDownIcon className="ml-auto size-4 text-slate-500 group-open:rotate-180" />
    </summary>
    <div className="grid items-start gap-6 border-t border-slate-200 p-4 @4xl/studio:grid-cols-[1fr_1.15fr] @4xl/studio:p-6">
      <dl className="space-y-5 leading-6 [&_dt]:mb-1 [&_dt]:text-base [&_dt]:font-semibold [&_dt]:text-slate-900 [&_code]:text-[0.8125rem] [&_code]:text-blue-800">
        <div>
          <dt>Define the graph</dt>
          <dd>Build two tables with <code>tbl_def</code>. Give each Node a string <code>id</code> and <code>label</code>.
            Each Link needs a string <code>id</code>, <code>source</code>, <code>target</code> and <code>kind</code>.</dd>
          <dd className="mt-2">Add properties with <code>str</code>, <code>i64</code>, <code>f64</code> or <code>bool</code>.
            For a Node match alone, use <code>knowledge_graph(nodes)</code>.</dd>
        </div>
        <div>
          <dt>Match Nodes</dt>
          <dd>Start with <code>node("t").with_label("Token")</code>. Narrow the match with <code>with_identity("t1")</code> or
            {' '}<code>with_property("form", "runs")</code>. Chained properties must all match. Use <code>null</code> for a missing value in an existing column.</dd>
        </div>
        <div>
          <dt>Follow Links</dt>
          <dd>Choose <code>outgoing</code> or <code>incoming</code>. Use <code>with_type</code> to select a Link kind.
            Repeat a Node variable to return to the same Node. A Path can use each Link only once.</dd>
        </div>
        <div>
          <dt>Filter a Path</dt>
          <dd>Compare a column with a value or another column in <code>gql_where</code>.
            Use <code>eq</code> or <code>ne</code> for equality tests and <code>lt</code>, <code>le</code>, <code>gt</code> or <code>ge</code> for numeric order.
            All conditions must hold.</dd>
        </div>
        <div>
          <dt>Shape the result</dt>
          <dd>Name each output with <code>alias</code>. Pair a grouping key with <code>count()</code> to count non-null values.
            Use <code>gql_return_distinct</code> for unique rows.</dd>
          <dd className="mt-2">Sort with <code>asc</code> or <code>desc</code> before applying <code>limit</code>.
            Select a result row to inspect its bound Paths.</dd>
        </div>
      </dl>
      <Example />
    </div>
    <p className="border-t border-slate-200 px-5 py-3 text-xs leading-5">
      <strong className="mr-2 text-slate-800">Inline limits</strong>
      1,000 rows × 32 columns per table · {maxInlineHops} directed hops · 1,000 candidate paths per hop
    </p>
  </details>;
}
