import { FrameReference } from '../frame-reference';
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

export function LanguageReference() {
  return <FrameReference language="BF" title="Count Links per Token" example={example}
    expected={<><code>runs → 2</code><span className="mx-3 text-slate-500">·</span><code>ran → 1</code></>}
    limits={<>1,000 rows × 32 columns per table · {maxInlineHops} directed hops · 1,000 candidate paths per hop</>}>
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
  </FrameReference>;
}
