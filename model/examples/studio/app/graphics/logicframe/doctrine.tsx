import { useId, useRef, useState } from 'react';
import { BookOpenIcon, XMarkIcon } from '@heroicons/react/24/outline';
import type { Studies, Study } from '@/schema/baseframe';

export function Doctrine({ principle, frame }: { principle: string; frame: Studies[Study] }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [expanded, setExpanded] = useState(false);
  const title = useId();
  return (
    <>
      <button type="button" aria-haspopup="dialog" onClick={() => { dialog.current?.showModal(); dialog.current?.scrollTo?.(0, 0); }}
        className="flex items-center gap-1.5 text-blue-700 hover:underline">
        <BookOpenIcon className="w-4" />Doctrine
      </button>
      <dialog ref={dialog} aria-labelledby={title}
        className="m-0 ml-auto h-dvh max-h-none w-full max-w-lg overflow-y-auto bg-white p-0 text-left text-slate-900 shadow-xl backdrop:bg-slate-950/30">
        <header className="sticky top-0 z-10 flex items-center justify-between border-b bg-white px-6 py-4">
          <h2 id={title} className="flex items-center gap-2 text-lg font-semibold">
            <BookOpenIcon className="w-5 text-blue-700" />Doctrine
          </h2>
          <button type="button" aria-label="Close Doctrine" className="rounded-md p-2 hover:bg-slate-100"
            onClick={() => dialog.current?.close()}>
            <XMarkIcon className="w-5" />
          </button>
        </header>
        <div className="space-y-6 p-6 text-sm leading-6 [overflow-wrap:anywhere]">
          <section className="space-y-3">
            <h3 className="text-lg font-semibold">034 · What counts as an observation?</h3>
            <p>{principle}</p>
          </section>
          <section className="space-y-2 rounded-xl bg-blue-50 p-4">
            <h3 className="font-semibold">Count Tokens and analyses</h3>
            <p>Follow the two paths through “runs”. How many Tokens did you visit?
              In the independent unigram study, which two Tokens give “sing” its score?</p>
          </section>
          <details onToggle={event => setExpanded(event.currentTarget.open)}>
            <summary className="cursor-pointer font-medium">Recorded study · JSON</summary>
            {expanded && <pre className="mt-2 whitespace-pre-wrap rounded-lg bg-slate-100 p-3 text-xs">{JSON.stringify(frame, null, 2)}</pre>}
          </details>
          <p className="font-mono text-xs text-slate-500">gds/examples/dataset_bf_path_gql_surprisal.rs</p>
        </div>
      </dialog>
    </>
  );
}
