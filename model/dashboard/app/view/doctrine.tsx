'use client';

import { useId, useRef } from 'react';
import Link from 'next/link';
import { ArrowRightIcon, BookOpenIcon, XMarkIcon } from '@heroicons/react/24/outline';
import type { doctrineReading } from '@model/doctrine';

export function DoctrineHelp({ reading }: { reading: ReturnType<typeof doctrineReading> }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const title = useId();
  return (
    <>
      <button type="button" aria-haspopup="dialog" onClick={() => dialog.current?.showModal()}
        className="flex items-center gap-1.5 text-blue-700 hover:underline">
        <BookOpenIcon className="w-4" />Doctrine
      </button>
      <dialog ref={dialog} aria-labelledby={title}
        className="m-0 ml-auto h-dvh max-h-none w-full max-w-lg overflow-y-auto bg-white p-0 text-left text-slate-900 shadow-xl backdrop:bg-slate-950/30">
        <header className="sticky top-0 flex items-center justify-between border-b bg-white px-6 py-4">
          <h2 id={title} className="flex items-center gap-2 text-lg font-semibold">
            <BookOpenIcon className="w-5 text-blue-700" />Doctrine
          </h2>
          <button type="button" aria-label="Close Doctrine" className="rounded-md p-2 hover:bg-slate-100"
            onClick={() => dialog.current?.close()}>
            <XMarkIcon className="w-5" />
          </button>
        </header>
        <div className="space-y-6 p-6 text-sm leading-6 [overflow-wrap:anywhere]">
          <section>
            <h3 className="mb-3 text-xl font-semibold">{reading.heading}</h3>
            <blockquote className="border-l-2 border-blue-500 pl-4 text-slate-700">
              {reading.introduction.split('`').map((part, i) => i % 2 ? <code key={i}>{part}</code> : part)}
            </blockquote>
            <p className="mt-2 font-mono text-xs text-slate-500">gds/Doctrine/REFERENCES/{reading.reference}</p>
          </section>
          {reading.lesson && <section className="space-y-3 border-t pt-5">
            <h3 className="font-semibold">{reading.lesson.title}</h3>
            <p>{reading.lesson.principle}</p>
            <p className="font-mono text-xs text-slate-500">gds/Doctrine/EXEMPLARS/{reading.lesson.path}</p>
          </section>}
          <section className="space-y-3 border-t pt-5">
            <p className="text-xs font-medium uppercase tracking-wider text-blue-700">Workbench</p>
            <h3 className="text-base font-semibold">{reading.title}</h3>
            <p>{reading.exercise}</p>
            <p className="font-mono text-xs text-slate-600">gds/examples/{reading.example}.rs</p>
            <details>
              <summary className="cursor-pointer font-medium">Recorded example output</summary>
              <pre className="mt-2 whitespace-pre-wrap rounded-lg bg-slate-100 p-3 text-xs leading-5">{reading.evidence}</pre>
              <p className="mt-2 font-mono text-xs text-slate-500">gds/fixtures/{reading.fixture}</p>
            </details>
          </section>
          <Link href={reading.related} onClick={() => dialog.current?.close()}
            className="inline-flex items-center gap-2 text-blue-700 hover:underline">
            {reading.link}<ArrowRightIcon className="w-4" />
          </Link>
        </div>
      </dialog>
    </>
  );
}
