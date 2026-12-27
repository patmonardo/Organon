import { widgetHref } from '@/data/pinakes/studio-links';
import { useMemo, useState, type ReactNode } from 'react';
import Link from 'next/link';
import { PrinterIcon } from '@heroicons/react/24/outline';
import { CountBars } from '@sdk/graphics/chart/count-bars';
import { methodHref } from '@/data/pinakes/entries';
import type { WidgetCatalogModel } from '@/data/pinakes/widget-catalog';
import { examples, inspectSchema, sampleAt } from '@/data/metaframe/sml';
import { ClaimCase } from '../metaframe/claim-case';
import css from './widget-sheets.module.css';

type Entry = WidgetCatalogModel['widgets'][number];
const modes = {
  Recording: 'Inspect a saved result. Selection can change locally.',
  Kernel: 'A Rust operation supplies evidence. Studio may reuse a cached result.',
  Studio: 'TypeScript computes or changes the view locally.',
  Maxima: 'Run a symbolic operation with the local Maxima executable.',
  Export: 'Read the generated command. A proof still needs a successful prover run.',
} satisfies Record<Entry['model']['mode'], string>;

function Source({ file, children }: { file: string; children: ReactNode }) {
  return <Link prefetch={false} href={{ pathname: '/runtime/source', query: { file } }}>{children}</Link>;
}

const sections = ['Read', 'Choose', 'Trace', 'Build', 'Design', 'MVC'] as const;
function Sheet({ name, title, children }: {
  name: typeof sections[number]; title: string; children: ReactNode;
}) {
  return <article id={name} className={css.sheet}>
    <div className={css.kicker}><Link href={widgetHref({ sheets: true })} prefetch={false}>Studio widget cheat sheets</Link> / {name}
      <span>0{sections.indexOf(name) + 1}　/　0{sections.length}</span></div>
    <h3>{title}</h3>
    {children}
  </article>;
}

function Read({ widgets }: WidgetCatalogModel) {
  const [mode, select] = useState<Entry['model']['mode']>('Kernel');
  const items = Object.keys(modes).map(key => {
    const id = key as Entry['model']['mode'];
    return { id, label: id, count: widgets.filter(w => w.model.mode === id).length };
  });
  const matches = widgets.filter(w => w.model.mode === mode);
  return <Sheet name="Read" title="What happens when I click?">
    <p>Read the Catalog as a knowledge base of <strong>Studio technē</strong>. Each example teaches a technique
      you can try, inspect and reuse. Pick a bar to see which widgets use that kind of computation.</p>
    <div className={css.pair}>
      <div><h4>Where the result comes from</h4>
        <CountBars label="Examples by execution mode" items={items} selected={mode} onSelect={select} />
      </div>
      <div aria-live="polite">
        <h4>{mode} · {matches.length} of {widgets.length} examples</h4>
        <p>{modes[mode]}</p>
        <ul>{matches.slice(0, 3).map(w =>
          <li key={w.id}><Link prefetch={false} href={w.href}>{w.name} ↗</Link></li>)}</ul>
        <p className={css.small}>Showing {Math.min(matches.length, 3)} of {matches.length} · Selected ID　<code>{mode}</code></p>
      </div>
    </div>
    <h4>One Form in execution</h4>
    <p>Read this interaction through the three moments of MVC. Follow the selected ID through all three.</p>
    <dl>
      <div><dt>Being · Model</dt><dd>Each catalog entry has one mode. Grouping the entries gives each bar an ID, a label and a count.</dd></div>
      <div><dt>Essence · View</dt><dd>Bar length shows relative frequency. The list reveals which examples contribute to the selected count.</dd></div>
      <div><dt>Concept · Controller</dt><dd>The bar reports its ID. The parent changes the selection and supplies both views with the new state.</dd></div>
    </dl>
    <div className={css.note}><strong>What can we reuse?</strong> The same <code>CountBars</code> control
      selects a Plugin in the Widget Browser and a word in BIBFRAME. The parent decides what the ID means.
      Use Tab to reach a bar and Enter to select it.</div>
    <p className={css.small}>The Catalog indexes working examples. An entry can describe a single control, a view or a whole study.
      Only some controls already live in the shared graphics library.</p>
    <div className={css.key}>
      {items.map(({ id }) => <p key={id}><strong>{id}</strong>　{modes[id]}</p>)}
    </div>
  </Sheet>;
}

function Choose({ widgets }: WidgetCatalogModel) {
  return <Sheet name="Choose" title="Which widget answers my question?">
    <p>Choose the question to open the study. Choose the widget name for instructions, expected evidence and source.</p>
    {[...new Set(widgets.map(w => w.family))].map(family =>
      <section className={css.group} key={family}>
        <h4>{family}</h4>
        {widgets.filter(w => w.family === family).map(w => <div key={w.id}>
          <Link prefetch={false} href={w.href}>{w.question}</Link>
          <Link prefetch={false} href={widgetHref({ widget: w.id })}>{w.name}</Link>
          <span>{w.model.mode}</span>
        </div>)}
      </section>)}
    <p className={css.small}>The mode describes the featured interaction. A related API link opens a contract.
      To check actual calls, connect Monitor before running the operation.</p>
  </Sheet>;
}

const app = 'model/examples/studio/app/';
function Trace() {
  return <Sheet name="Trace" title="Three mentions, two Hubs">
    <p><Link prefetch={false} href={widgetHref({ widget: 'concordance' })}>Open the concordance card</Link> and choose
      <strong> Open example</strong>. Search for <strong>Hegel</strong> with all four fields selected.
      Leave “Only Hubs tagged English” off. Predict which count will change if you exclude MARC headings.</p>
    <div className={css.pair}>
      <div>
        <h4>All fields · 3 mentions</h4>
        <p><code>n187579</code>　Title</p>
        <p><code>n187579</code>　MARC heading</p>
        <p><code>n316074</code>　Citation</p>
      </div>
      <div>
        <h4>Without headings · 2 mentions</h4>
        <p><code>n187579</code>　Title</p>
        <p className={css.small}>The title still identifies the first Hub.</p>
        <p><code>n316074</code>　Citation</p>
      </div>
    </div>
    <div className={css.note}><strong>Two Hubs in both cases.</strong> A mention counts one occurrence in a field.
      A distinct Hub counts one ID across all selected fields. The title and heading share an ID.
      These results describe the Studio recording of Library of Congress Hubs.</div>
    <h4>Follow the evidence back to the Kernel</h4>
    <p>Pick a frequent word. Follow the same word from the event to the highlighted text.
      The links open the implementation in a local checkout.</p>
    <dl>
      <div><dt><Source file={app + 'graphics/baseframe/hub-corpus.tsx'}>1　HubCorpus</Source></dt>
        <dd>The bar sends a word to the parent. It keeps the field and language filters, changes the word and returns to page one.</dd></div>
      <div><dt><Source file={app + 'controller/baseframe.ts'}>2　findMentions</Source></dt>
        <dd>The BaseFrame Controller passes the query and Studio API to the data model.</dd></div>
      <div><dt><Source file={app + 'data/pinakes/hub-corpus.ts'}>3　readHubCorpus</Source></dt>
        <dd>Studio builds an index for each field on first use. Subsequent searches reuse the indexes, so a click can produce no new Kernel request.</dd></div>
      <div><dt><Source file="gds/src/applications/collections/direct/corpus.rs">4　word_index</Source></dt>
        <dd>Rust returns terms and positions. Each position gives the term ID and two UTF-8 byte offsets. Studio uses those offsets to highlight the original text.</dd></div>
    </dl>
    <p className={css.small}>Compare the <Link prefetch={false} href={methodHref('logicframe.wordIndex')}>logicframe.wordIndex contract</Link> with
      the two views. Frequency ranks spellings. Concordance shows occurrences. The same index supports both.</p>
    <h4>Try a second change</h4>
    <p>Open Hub <code>n187579</code> from the title. Switch from Record to Graph and back.
      Compare the title and the destination of the Library of Congress link. Choose “Back to Hegel in context”. What stayed put?</p>
    <p className={css.small}>Both views point to the same Hub. The concordance keeps your word and field selection.
      Those are two different kinds of identity for a widget designer to preserve.</p>
  </Sheet>;
}

const products = [
  { id: 'paper', label: 'Paper', count: 2 },
  { id: 'ink', label: 'Ink', count: 0 },
];

function ProductCounts() {
  const [id, select] = useState('paper');
  const product = products.find(p => p.id === id)!;
  return <>
    <CountBars label="Suppliers per product" items={products} selected={id} onSelect={select} />
    <p role="status">{product.label} · {product.count} suppliers</p>
  </>;
}

function Build() {
  return <Sheet name="Build" title="How much do I need to build?">
    <p>Start with a decision a person can make. For example, which product should I inspect first
      if I want to find a gap in the supplier list?</p>
    <h4>Reuse the interaction</h4>
    <p>Here is a small TSX example with illustrative counts. The parent supplies the rows and keeps the selected product.
      A zero count stays selectable.</p>
    <div className={css.pair + ' ' + css.demo}><ProductCounts /></div>
    <pre>{`'use client'
import { useState } from 'react'
import { CountBars } from '@sdk/graphics/chart/count-bars'

const products = [
  { id: 'paper', label: 'Paper', count: 2 },
  { id: 'ink', label: 'Ink', count: 0 },
]

export function ProductCounts() {
  const [id, select] = useState('paper')
  const product = products.find(p => p.id === id)!
  return <>
    <CountBars label="Suppliers per product" items={products}
      selected={id} onSelect={select} />
    <p role="status">{product.label} · {product.count} suppliers</p>
  </>
}`}</pre>
    <p>Try <strong>Ink</strong>. The callback receives <code>ink</code> and the status reads “Ink · 0 suppliers”.
      Compare with <Link prefetch={false} href={widgetHref({ widget: 'coverage' })}>Supplier coverage</Link> for a working study with a Kernel check.</p>
    <h4>Choose what to share</h4>
    <dl>
      <div><dt>Same interaction</dt><dd>Reuse <Source file="model/src/graphics/chart/count-bars.tsx">CountBars</Source> for counts or
        {' '}<Source file={app + 'graphics/dataframe/frame.tsx'}>FrameTable</Source> for cells. FrameTable lives in the DataFrame Plugin.</dd></div>
      <div><dt>New perspective</dt><dd>Prepare typed rows under <code>app/data/</code>. Compose the view under <code>app/graphics/</code>.
        Keep stable IDs and clear stale evidence when the input changes.</dd></div>
      <div><dt>New computation</dt><dd>Check the Catalog for an existing Component method. Add a Kernel operation only when the needed evidence is missing. Check the reply and show failures.</dd></div>
      <div><dt>Ready to publish</dt><dd>Add a <Source file={app + 'data/pinakes/widgets.ts'}>widget entry</Source> with the question, deep link, source, mode, input, action and expected result. Registration indexes existing code. App generation remains separate.</dd></div>
    </dl>
  </Sheet>;
}

const start = examples.pairs.source;
const changed = start.replace('n + 1', 'n + 2');
const repaired = changed.replace('= n', '= 2*n + 1');
const designer = '/metaframe?study=sml&perspective=rsx';

function DesignStudy() {
  const [source, write] = useState(start);
  const [point, choose] = useState(5);
  const { design, error } = useMemo(() => inspectSchema(source), [source]);
  return <Sheet name="Design" title="RSX : TSX :: SML">
    <p><strong>One draft, two readings.</strong> SML states a claim about adding a member to a group.
      The RSX text preserves the operations. The TSX widget lets you test an input. Both read the same
      {' '}<code>Design</code> from <Source file={app + 'data/metaframe/sml.ts'}>readSchema</Source>.</p>
    <div className={css.editor}>
      <div className="flex flex-wrap items-center gap-2">
        <strong className="mr-auto">Edit SML</strong>
        {([['Original', start], ['Add two', changed], ['Repair', repaired]] as const).map(([label, draft]) =>
          <button key={label} type="button" aria-pressed={source === draft} onClick={() => write(draft)}
            className="rounded-md border border-slate-300 px-3 py-1 text-sm aria-pressed:bg-indigo-800 aria-pressed:text-white">{label}</button>)}
      </div>
      <textarea value={source} onChange={e => write(e.target.value)} aria-label="Practice SML source"
        aria-invalid={!design} spellCheck={false} rows={7} maxLength={3000}
        className="mt-3 w-full rounded-lg border-slate-300 font-mono text-sm leading-6" />
      {design ? <>
        <h4>Pure RSX · design.rsx</h4>
        <pre aria-label="Practice RSX">{design.rsx}</pre>
        <h4>TSX · ClaimCase</h4>
        <ClaimCase design={design} row={sampleAt(design, point)} choose={choose} />
      </> : <p role="alert" className="rounded-lg bg-amber-50 p-3 text-amber-950">{error}</p>}
    </div>
    <div className={css.key}>
      <p><Link href={widgetHref({ sheets: true }) + '#Design'} prefetch={false}>Open the interactive sheet in Studio</Link> to edit the claim and choose an input.</p>
      <h4>SML · Original</h4>
      <pre>{start}</pre>
      <h4>Pure RSX · design.rsx</h4>
      <pre>{inspectSchema(start).design?.rsx}</pre>
    </div>
    <h4>Two changes worth distinguishing</h4>
    <dl>
      <div><dt>Change the input</dt><dd>At <code>n = 5</code>, the original gives 5 on both sides.
        Select 6. Both values become 6. Only the selected row changed. The claim and its RSX text stayed fixed.</dd></div>
      <div><dt>Change the claim</dt><dd>Return to 5. Choose <strong>Add two</strong> and look for <code>(add n 2)</code>.
        The left side becomes 11 and the right stays 5. Choose <strong>Repair</strong> to change the right side to
        {' '}<code>2*n + 1</code>. Both sides now give 11.</dd></div>
    </dl>
    <div className={css.note}><strong>What does the check establish?</strong> One unequal row refutes a claim.
      A matching row tells you about that input. The <Link href={designer} prefetch={false}>SML Designer</Link> also
      subtracts the two exact polynomials. A zero polynomial establishes an identity over the reals.</div>
    <p className={css.small}>This practice draft stays on this page. Open the Designer for its own saved draft.
      Its Pure RSX tab uses the same <Source file={app + 'graphics/metaframe/claim-case.tsx'}>ClaimCase</Source> widget.</p>
  </Sheet>;
}

function Mvc() {
  return <Sheet name="MVC" title="What does the transducer do?">
    <p>At design time, <code>readSchema(source)</code> parses one SML draft. It keeps the original function calls in a tree
      and expands them separately for exact arithmetic. A handwritten TSX view reads the resulting model.</p>
    <pre>{`SML draft  →  readSchema  →  Design
                            ├─ left.tree, right.tree  →  RSX text
                            └─ left.poly, right.poly  →  samples  →  TSX`}</pre>
    <h4>Follow one request through MetaFrame</h4>
    <dl>
      <div><dt>Model · Being</dt><dd><Source file={app + 'model/metaframe.ts'}>MetaFrameModel.load</Source> reads <code>study=sml</code> and
        {' '}<code>perspective=rsx</code>. In the browser, the SML model supplies the declarations, assumptions, equality and evidence.</dd></div>
      <div><dt>View · Essence</dt><dd>The generated <Source file={app + 'view/metaframe.ts'}>MetaFrameView</Source> mounts the Plugin.
        {' '}<Source file={app + 'graphics/metaframe/sml-designer.tsx'}>SmlDesigner</Source> renders the same draft as a schema, cases or RSX.
        The TSX is already written. Studio generates the expression text.</dd></div>
      <div><dt>Controller · Concept</dt><dd><Source file={app + 'controller/metaframe.ts'}>MetaFrameController</Source> loads the Model and binds
        server actions. Local handlers in the Designer own edits, perspective and input selection. These events stay in the browser.</dd></div>
    </dl>
    <h4>The TSX event contract</h4>
    <pre>{`<ClaimCase design={design}
  row={sampleAt(design, point)} choose={choose} />`}</pre>
    <p>Pick a number in <Link href={designer} prefetch={false}>Pure RSX</Link>. The widget calls <code>choose(number)</code>.
      Cases highlights the selected input. Algebra moves its slider. An edit reparses SML. Invalid source clears the old output.</p>
    <h4>Which RSX am I looking at?</h4>
    <dl>
      <div><dt><Link href={designer} prefetch={false}>SML Designer</Link></dt><dd>Prints a polynomial schema as nested expressions.
        Studio evaluates the polynomials locally. Rust never receives this text.</dd></div>
      <div><dt><Link href="/metaframe?study=rsx&example=functions" prefetch={false}>RSX Designer</Link></dt><dd>Parses a separate set language.
        {' '}<Source file={app + 'data/metaframe/rsx.ts'}>evaluateStudy</Source> runs it in TypeScript over observations.</dd></div>
      <div><dt><Link href="/baseframe?study=bibframe" prefetch={false}>BIBFRAME</Link></dt><dd>Choose RSX · RustScript to see a fixed Rust program.
        Collect &amp; verify runs the compiled example against local Parquet files.</dd></div>
    </dl>
  </Sheet>;
}

export function WidgetSheets({ widgets, back }: WidgetCatalogModel & { back: string }) {
  return <section className={css.guide} aria-label="Widget cheat sheets">
    <nav className={css.tools} aria-label="Widget cheat sheets">
      <Link href={back} prefetch={false}>← Widget Browser</Link>
      {sections.map(name => <a key={name} href={'#' + name}>{name}</a>)}
      <button onClick={() => window.print()}><PrinterIcon className="size-4" /> Print or save PDF</button>
    </nav>
    <Read widgets={widgets} />
    <Choose widgets={widgets} />
    <Trace />
    <Build />
    <DesignStudy />
    <Mvc />
  </section>;
}
