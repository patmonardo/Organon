'use client';

import { useEffect, useRef, useTransition } from 'react';
import { useRouter, useSearchParams } from 'next/navigation';
import { MagnifyingGlassIcon, XMarkIcon } from '@heroicons/react/24/outline';

export default function Search({ placeholder, label = 'Search' }: { placeholder: string; label?: string }) {
  const params = useSearchParams();
  const router = useRouter();
  const query = params.get('query') ?? '';
  const input = useRef<HTMLInputElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const composing = useRef(false);
  const [pending, startTransition] = useTransition();

  function cancel() {
    clearTimeout(timer.current);
    timer.current = undefined;
  }

  useEffect(() => () => cancel(), []);
  // Restore URL state on history navigation without replacing a newer draft.
  useEffect(() => {
    if (input.current && !timer.current && !composing.current && !pending) {
      input.current.value = query;
    }
  }, [query, pending]);

  function submit(value: string) {
    cancel();
    const next = new URLSearchParams(params);
    if (value) next.set('query', value);
    else next.delete('query');
    next.set('page', '1');
    startTransition(() => router.replace('?' + next.toString(), { scroll: false }));
  }

  function schedule(value: string) {
    cancel();
    if (composing.current) return;
    if (!value) submit('');
    else timer.current = setTimeout(() => submit(value), 250);
  }

  return (
    <form role="search" aria-label={label} aria-busy={pending} className="relative"
      onSubmit={event => {
        event.preventDefault();
        if (input.current && !composing.current) submit(input.current.value);
      }}>
      <input type="search" name="query" aria-label={label} ref={input}
        placeholder={placeholder} defaultValue={query}
        onCompositionStart={() => { composing.current = true; cancel(); }}
        onCompositionEnd={event => { composing.current = false; schedule(event.currentTarget.value); }}
        onChange={event => schedule(event.currentTarget.value)}
        className="peer block h-11 w-full rounded-lg border-slate-300 bg-surface pl-10 pr-11 text-sm text-ink placeholder:text-slate-500 focus:border-action focus:ring-action [&::-webkit-search-cancel-button]:hidden" />
      <MagnifyingGlassIcon aria-hidden="true"
        className="pointer-events-none absolute left-3 top-3 size-5 text-slate-500" />
      <button type="button" aria-label="Clear search"
        className="absolute right-1 top-1 rounded-md p-2 text-slate-500 hover:bg-slate-100 hover:text-ink peer-placeholder-shown:hidden"
        onClick={() => {
          if (input.current) {
            input.current.value = '';
            input.current.focus();
          }
          submit('');
        }}>
        <XMarkIcon aria-hidden="true" className="size-5" />
      </button>
    </form>
  );
}
