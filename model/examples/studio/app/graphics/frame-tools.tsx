export function FrameTools<T extends string>({ tools, mode, open }: {
  tools: Record<T | 'workspace', string>;
  mode: T | 'workspace';
  open: (mode: T | 'workspace') => void;
}) {
  return <div className="flex flex-wrap items-center gap-3 text-sm">
    {mode !== 'workspace' && <button type="button" className="font-medium text-blue-700 hover:underline"
      onClick={() => open('workspace')}>← Workspace</button>}
    <label className="flex items-center gap-2 font-medium text-slate-600">
      Tools
      <select className="rounded-lg border-slate-300 py-2 pl-3 pr-9 text-sm text-slate-900" value={mode}
        onChange={event => open(event.target.value as typeof mode)}>
        {Object.entries<string>(tools).map(([key, title]) => <option key={key} value={key}>{title}</option>)}
      </select>
    </label>
  </div>;
}
