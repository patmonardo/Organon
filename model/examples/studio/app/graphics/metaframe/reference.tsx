import { examples, type Example } from '@/data/metaframe/programs';
import { FrameReference } from '../frame-reference';

const studies = {
  terms: {
    expected: <>“judgment” (8) and “syllogism” (9). The Kernel admits two Features and refuses two.</>,
    exercise: <>In <strong>Model</strong>, change <code>noun</code> to <code>verb</code>. Apply the edit and collect again.
      The Kernel now admits <code>verb_flag</code>. The rows stay the same because the Plan only filters by length.</>,
  },
  readings: {
    expected: <>Only <code>t1</code> receives both marks. Its Word is “concept”.</>,
    exercise: <>In <strong>Feature</strong>, select <code>selected</code> and change <code>intersection</code> to <code>union</code>.
      Apply and collect again. Expand the image for <code>selected</code>. Five Tokens map to four Words because “judgment” occurs twice.</>,
  },
  offers: {
    expected: <>The three active suppliers cover five products. They leave “Boxes” uncovered.</>,
    exercise: <>In <strong>Plan</strong>, change the mapping from <code>relation</code> to <code>image</code>.
      Apply and collect again. The Kernel rejects the repeated supplier ID because one supplier can offer several products.
      Undo the edit to restore the relation.</>,
  },
} satisfies Record<Example, { expected: React.ReactNode; exercise: React.ReactNode }>;

export function LanguageReference({ example, script }: { example: Example; script: string }) {
  const study = studies[example];
  return <FrameReference language="MF" title={examples[example].title + ' · Starting script'} example={script}
    expected={study.expected} exercise={<><strong className="text-slate-900">Try it. </strong>{study.exercise}</>}
    limits="1,000 rows × 32 input columns · 1–16 Features · 8 operators per expression · 1–16 mapping predicates · 1–32 output columns">
    <div>
      <dt>Define the source</dt>
      <dd>Declare one table with <code>tbl_def</code>. Give each column an equal-length array
        using <code>str</code>, <code>i64</code>, <code>f64</code> or <code>bool</code>. Use <code>null</code> for a missing value.</dd>
    </div>
    <div>
      <dt>Choose a Model</dt>
      <dd>Choose <code>model("offers")</code> or <code>tagger("terms", "noun")</code>.
        The tagger declares a fixed <code>noun</code> or <code>verb</code> mark for the Model.</dd>
      <dd className="mt-2">Compose <code>logic(model, features, plan)</code> and attach the table
        with <code>bind(terms, design)</code>. The one-step form is <code>meta_frame(terms, model, features, plan)</code>.</dd>
    </div>
    <div>
      <dt>Build Features in order</dt>
      <dd>Give each Feature a new name. <code>feature("token_len", len_chars("token"))</code> counts characters.
        An optional third argument such as <code>"verb"</code> requires a matching mark.</dd>
      <dd className="mt-2">Read a source column or an earlier Feature with <code>col("token_len").gt(7)</code>.
        Test equality with <code>eq</code> or <code>ne</code>. For numbers use <code>gt</code>, <code>ge</code>, <code>lt</code> or <code>le</code>,
        and calculate with <code>add</code>, <code>sub</code>, <code>mul</code> or <code>div</code>.</dd>
      <dd className="mt-2">Combine Boolean columns with <code>set_op("intersection", "a", "b")</code>.
        Choose <code>union</code> for either, <code>difference</code> for left only or <code>symmetric</code> for exactly one.</dd>
    </div>
    <div>
      <dt>Compose a Plan</dt>
      <dd>Start with <code>plan()</code>. Optionally keep matching rows with <code>select_where("is_long")</code>,
        then add a mapping if needed. Finish with <code>project("token", "token_len")</code> to choose the columns and their order.</dd>
      <dd className="mt-2">Use <code>image("id", "word", "a")</code> for unique input IDs or
        {' '}<code>relation("supplier", "product", "active")</code> for many-to-many links.
        Project both text columns and each Boolean predicate. Repeated inputs must agree on each predicate.</dd>
    </div>
    <div>
      <dt>Read the collection</dt>
      <dd><strong>Collect</strong> reports which Features the Kernel admitted and why it refused others.
        A Plan can still run if it never needs the refused Features. Open <strong>Execution</strong> to compare the authored and optimized plans.</dd>
      <dd className="mt-2">For each mapping, the image contains outputs reached by matching inputs.
        The preimage includes every input that reaches those outputs, even if it didn’t match the predicate itself.</dd>
    </div>
  </FrameReference>;
}
