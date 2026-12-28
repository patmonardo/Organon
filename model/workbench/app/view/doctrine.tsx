'use client';

import { useId, useRef, type ReactNode } from 'react';
import Link from 'next/link';
import { ArrowRightIcon, ArrowUpRightIcon, BookOpenIcon, XMarkIcon } from '@heroicons/react/24/outline';
import type { doctrineReading } from '@model/doctrine';

export function DoctrineDialog({ children }: { children: ReactNode }) {
  const dialog = useRef<HTMLDialogElement>(null);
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
          {children}
        </div>
      </dialog>
    </>
  );
}

export function DoctrineHelp({ reading, children }: {
  reading: ReturnType<typeof doctrineReading>; children?: ReactNode;
}) {
  const lesson = reading.lesson;
  return <DoctrineDialog>
    <section>
      <h3 className="mb-3 text-xl font-semibold">{reading.heading}</h3>
      <blockquote className="border-l-2 border-blue-500 pl-4 text-slate-700">
        {reading.introduction.split('`').map((part, i) => i % 2 ? <code key={i}>{part}</code> : part)}
      </blockquote>
      <p className="mt-2 font-mono text-xs text-slate-500">gds/Doctrine/REFERENCES/{reading.reference}</p>
    </section>
    {children}
    {lesson && <section className="space-y-2 rounded-xl border border-blue-100 bg-blue-50 p-4">
      <h3 className="font-semibold">{lesson.title}</h3>
      <p>{lesson.principle}</p>
      <a href={reading.related} target="_blank" rel="noopener" className="inline-flex items-center gap-2 font-medium text-blue-800 hover:underline">
        {reading.link}<ArrowUpRightIcon className="size-4" /><span className="sr-only"> (new tab)</span>
      </a>
    </section>}
    <section className="space-y-3 border-t pt-5">
      <p className="text-xs font-medium uppercase tracking-wider text-blue-700">Workbench</p>
      <h3 className="text-base font-semibold">{reading.title}</h3>
      <p>{reading.exercise}</p>
      <code className="block select-all rounded-lg bg-slate-100 px-3 py-2 text-xs text-slate-700">
        {'command' in reading ? reading.command : 'gds/examples.old/' + reading.example + '.rs'}
      </code>
      <details>
        <summary className="cursor-pointer font-medium">Recorded example output</summary>
        <pre className="mt-2 whitespace-pre-wrap rounded-lg bg-slate-100 p-3 text-xs leading-5">{reading.evidence}</pre>
        {'example' in reading && <p className="mt-2 font-mono text-xs text-slate-500">gds/fixtures.old/{reading.fixture}</p>}
      </details>
    </section>
    {!lesson && <Link href={reading.related} onClick={event => event.currentTarget.closest('dialog')?.close()}
      className="inline-flex items-center gap-2 text-blue-700 hover:underline">
      {reading.link}<ArrowRightIcon className="w-4" />
    </Link>}
  </DoctrineDialog>;
}
