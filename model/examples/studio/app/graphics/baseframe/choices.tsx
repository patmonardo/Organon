import clsx from 'clsx';

export function Choices<T extends string>({ label, options, value, select }: {
  label: string; options: Record<T, string>; value: T; select: (option: T) => void;
}) {
  return <div role="group" aria-label={label} className="flex flex-wrap gap-1 rounded-lg bg-slate-100 p-1">
    {(Object.keys(options) as T[]).map(key =>
      <button key={key} type="button" aria-pressed={value === key} onClick={() => select(key)}
        className={clsx('rounded-md px-3 py-2 text-sm font-medium', value === key
          ? 'bg-white text-blue-700 shadow-sm' : 'text-slate-600 hover:text-slate-950')}>
        {options[key]}
      </button>)}
  </div>;
}
