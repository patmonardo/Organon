import { ArrowUturnLeftIcon, FunnelIcon, IdentificationIcon, QueueListIcon } from '@heroicons/react/24/outline';

const components = { Model: IdentificationIcon, Feature: FunnelIcon, Plan: QueueListIcon };

export function Part<T extends string | number>({ name, prompt, options, value, select }: {
  name: keyof typeof components; prompt: string; options: [T, string][];
  value: T; select: (value: T) => void;
}) {
  const Icon = components[name];
  return <div role="group" aria-label={name} className="min-w-0">
    <h2 className="flex items-center gap-2 text-lg font-semibold"><Icon className="size-5 text-cyan-300" />{name}</h2>
    <p className="my-2 text-sm text-slate-300">{prompt}</p>
    <div className="grid grid-cols-2 gap-1 rounded-lg bg-slate-950/75 p-1">
      {options.map(([option, label]) => <button type="button" key={option} onClick={() => select(option)}
        aria-pressed={value === option} className="last:odd:col-span-2 rounded-md px-1.5 py-2 text-sm font-medium text-slate-300 hover:bg-slate-700 focus-visible:outline-white aria-pressed:bg-cyan-200 aria-pressed:text-slate-950">
        {label}
      </button>)}
    </div>
  </div>;
}

export function Triad({ children, rule, reset }: { children: React.ReactNode; rule: string; reset: () => void }) {
  return <section aria-label="MetaFrame design" className="rounded-xl bg-slate-900 bg-[radial-gradient(#ffffff14_1px,transparent_1px)] bg-[size:14px_14px] p-4 text-white sm:p-6">
    <div className="grid items-start gap-4 @3xl/studio:grid-cols-3 @3xl/studio:gap-6">{children}</div>
    <div className="mt-4 flex items-center justify-between gap-3 border-t border-slate-700 pt-3 text-sm text-cyan-50">
      <p><span className="mr-2 font-medium text-cyan-300">Nāma</span>{rule}</p>
      <button type="button" onClick={reset} className="flex shrink-0 items-center gap-1 rounded text-xs text-slate-300 hover:text-white">
        <ArrowUturnLeftIcon className="size-3.5" />Reset
      </button>
    </div>
  </section>;
}
