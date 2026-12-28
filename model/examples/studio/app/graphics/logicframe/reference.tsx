import Link from 'next/link';
import { examples, type Example } from '@/data/logicframe/programs';
import { runtimeHref } from '@/data/directory/entries';
import type { LogicFrameData } from '@/model/logicframe';
import { FrameReference } from '../frame-reference';

export function LanguageReference({ example, methods }: { example: Example; methods: LogicFrameData['methods'] }) {
  const { title, script, expected, exercise } = examples[example];
  return <FrameReference language="LF" title={title + ' · Starting script'} example={script}
    expected={expected} exercise={<><strong className="text-slate-900">Try it. </strong>{exercise}</>}
    limits="1–256 documents · 4,096 UTF-16 code units per document · Threshold 0–4,096 · 1–2 claims">
    <div>
      <dt>Corpus · Define the domain</dt>
      <dd>Pass a list of texts to <code>logic_frame</code>. Each position gives one document its ID,
        starting at <code>doc/0</code>. Identical texts keep distinct IDs. Deleting a document renumbers later IDs.</dd>
    </div>
    <div>
      <dt>Language · Interpret Long(x)</dt>
      <dd>The second argument sets a strict threshold. In <code>logic_frame(["sea", "river"], 3)</code>,
        only <code>doc/1</code> satisfies <code>Long(x)</code>. The Kernel counts Unicode code points.
        Tokenization is a separate operation.</dd>
    </div>
    <div>
      <dt>Logic · Choose the claims</dt>
      <dd>Give <code>.evaluate([...])</code> one or both of these exact strings.</dd>
      <dd className="mt-2"><code>"all x.Long(x)"</code> asks whether every document satisfies Long.
        One counterexample makes it false.</dd>
      <dd className="mt-2"><code>"exists x.Long(x)"</code> asks whether any document satisfies Long.
        One witness makes it true.</dd>
    </div>
    <div>
      <dt>Read the collection</dt>
      <dd><strong>Collect</strong> returns each claim’s truth value and one row per document.
        The IDs of rows with <code>long = true</code> form the extension of Long.
        Select a row to see how its length compares with the threshold.</dd>
    </div>
    <div>
      <dt>Explore the API in Runtime</dt>
      <dd className="flex flex-wrap gap-x-4 gap-y-1">
        {methods.map(({ id, source, description }) => <Link key={id} prefetch={false} href={runtimeHref(id)}
          title={source + ' · ' + description} className="font-mono text-xs text-blue-700 hover:underline">{id}</Link>)}
      </dd>
    </div>
  </FrameReference>;
}
