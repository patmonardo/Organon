import { useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { ChevronRightIcon, TableCellsIcon, ShareIcon } from '@heroicons/react/20/solid';
import { directorySources, type Directory } from './entries';

const colors: Record<string, string> = {
  Kernel: '#215ad1', Studio: '#0a897d', Recording: '#8253bf',
  Session: '#b36412', Catalog: '#be4971', Repository: '#526580',
};

export function SourceMark({ name }: { name: string }) {
  return <span className="inline-flex items-center gap-2 text-xs font-medium text-slate-700">
    <span className="size-2 rounded-full" style={{ backgroundColor: colors[name] ?? '#526580' }} />{name}
  </span>;
}

// One spoke per Plugin with one dot for each declared method.
export function DirectorySeal({ directory }: { directory: Directory }) {
  const { plugins, methods } = directory;
  return <svg viewBox="-94 -94 188 188" role="img" aria-label="One spoke per Plugin, one dot per method. Gold marks Frame collectors."
    className="absolute right-4 top-1/2 hidden size-[7.5rem] -translate-y-1/2 @[40rem]/studio:block">
    <title>One spoke per Plugin, one dot per method. Gold marks Frame collectors.</title>
    {[24, 41, 60, 81].map(r => <circle key={r} r={r} fill="none" stroke="#99caff" opacity=".25" strokeDasharray={r === 81 ? '2 4' : undefined} />)}
    {plugins.map((p, i) => <g key={p.id} transform={'rotate(' + (i * 360 / plugins.length) + ')'}>
      <path d="M0 -8 V-78" stroke="#92baff" opacity=".34" />
      <circle cy="-24" r="3.8" fill="#9ac1ff" />
      {methods.filter(m => m.plugin === p.id).map((m, j) =>
        <circle key={m.id} cy={-35 - j * 8} r="2.5" fill={m.frameCollector ? '#ffca78' : '#71efe1'} />)}
    </g>)}
    <circle r="8" fill="#84f6e5" /><circle r="4" fill="#ecffff" />
  </svg>;
}

// Give every method the same amount of space at both ends of a band.
// The extra space between sources leaves room for the labels on small groups.
function layout({ plugins, methods }: Directory) {
  const sources = directorySources(methods);
  const unit = 4;
  const sizes = plugins.map(p => methods.filter(m => m.plugin === p.id).length);
  const height = Math.max(plugins.length * Math.max(32, Math.max(...sizes) * unit + 4),
    sources.length * 42 + methods.length * unit);
  const gap = (height - methods.length * unit) / sources.length;
  const start = sizes.map((n, i) => (i + 0.5) * height / plugins.length - n * unit / 2);
  let end = 0;
  const targets = sources.map(source => {
    end += gap / 2;
    const center = end + source.count * unit / 2;
    const bands = source.links.map(({ plugin, count }) => {
      const index = plugins.findIndex(p => p.id === plugin);
      const width = count * unit;
      const from = start[index] + width / 2;
      const to = end + width / 2;
      start[index] += width;
      end += width;
      return { plugin, width, from, to, count };
    });
    end += gap / 2;
    return { ...source, center, bands, size: source.count * unit, color: colors[source.name] ?? '#526580' };
  });
  return { height, targets, sizes };
}

type Actions = { openPlugin: (id: string) => void; openSource: (name: string, plugin?: string) => void };

function Matrix({ plugins, targets, openPlugin, openSource }: Pick<Directory, 'plugins'> & Pick<ReturnType<typeof layout>, 'targets'> & Actions) {
  return <div className="overflow-auto">
    <table className="w-full border-separate border-spacing-1 text-[13px]" aria-label="Method counts by Plugin and source">
      <thead><tr>
        <th scope="col" className="sticky left-0 bg-white text-left">Plugin</th>
        {targets.map(t => <th key={t.name} scope="col" className="px-1 py-2 text-xs">
          <button onClick={() => openSource(t.name)} className="hover:underline" style={{ color: t.color }}>{t.name}</button>
        </th>)}
      </tr></thead>
      <tbody>{plugins.map(p => <tr key={p.id} className="group">
        <th scope="row" className="sticky left-0 bg-white pr-2 text-left font-medium">
          <button onClick={() => openPlugin(p.id)} className="whitespace-nowrap group-hover:text-blue-700 hover:underline">{p.name}</button>
        </th>
        {targets.map(t => {
          const n = t.links.find(l => l.plugin === p.id)?.count;
          return <td className="rounded bg-slate-50 text-center" key={t.name}>
            {n ? <button aria-label={p.name + ' · ' + t.name + ' · ' + n} onClick={() => openSource(t.name, p.id)}
              className="h-7 w-full rounded font-semibold tabular-nums hover:ring-2 hover:ring-blue-500"
              style={{ color: n >= 4 ? 'white' : t.color, backgroundColor: n >= 4 ? t.color : t.color + (n === 1 ? '17' : '32') }}>{n}</button>
              : <span className="text-slate-300">·</span>}
          </td>;
        })}
      </tr>)}</tbody>
    </table>
    <p className="mt-3 text-xs leading-5 text-slate-600">Select a count to see the methods at that intersection.</p>
  </div>;
}

export function Relationships({ directory, openPlugin, openSource }: { directory: Directory } & Actions) {
  const { height, targets, sizes } = layout(directory);
  const matrix = useSearchParams().get('display') === 'matrix';
  function setMatrix(show: boolean) {
    const url = new URL(location.href);
    if (show) url.searchParams.set('display', 'matrix');
    else url.searchParams.delete('display');
    window.history.replaceState(null, '', url);
  }
  const [focus, highlight] = useState('');
  const { plugins } = directory;
  function events(name: string) {
    return {
      onMouseEnter: () => highlight(name), onMouseLeave: () => highlight(''),
      onFocus: () => highlight(name), onBlur: () => highlight(''),
    };
  }
  return <section aria-label="Plugin relationships" className="@container/map">
    <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
      <h3 className="text-base font-semibold">Method sources</h3>
      <div className="flex rounded-lg bg-slate-100 p-1" role="group" aria-label="Relationship display">
        {([['Map', ShareIcon], ['Matrix', TableCellsIcon]] as const).map(([name, Icon]) =>
          <button key={name} aria-pressed={matrix === (name === 'Matrix')} onClick={() => setMatrix(name === 'Matrix')}
            className="flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium text-slate-600 aria-pressed:bg-white aria-pressed:text-blue-700 aria-pressed:shadow-sm">
            <Icon className="size-4" />{name}
          </button>)}
      </div>
    </div>
    {matrix ? <Matrix plugins={plugins} targets={targets} openPlugin={openPlugin} openSource={openSource} /> : <>
      <div className="mb-1 hidden justify-between @[32rem]/map:flex text-[11px] font-semibold uppercase tracking-widest text-slate-500">
        <span>Plugin</span><span>Source</span>
      </div>
      <div className="hidden grid-cols-[10.5rem_1fr_8rem] items-stretch @[32rem]/map:grid" style={{ height }}>
        <div className="grid">
          {plugins.map((plugin, i) => {
            const links = targets.filter(t => t.links.some(l => l.plugin === plugin.id));
            const active = !focus || focus === plugin.id || links.some(t => t.name === focus);
            return <button key={plugin.id} {...events(plugin.id)} onClick={() => openPlugin(plugin.id)}
              className="flex items-center justify-between gap-1 rounded-l-md px-2 text-left text-[13px] font-medium transition hover:bg-blue-50 hover:text-blue-800"
              style={{ opacity: active ? 1 : 0.42 }}>
              {plugin.name}
              <span className="font-mono text-xs text-slate-500">{links.find(t => t.name === focus)?.links.find(l => l.plugin === plugin.id)?.count
                ?? sizes[i]}</span>
            </button>;
          })}
        </div>
        <svg className="h-full w-full" preserveAspectRatio="none" viewBox={'0 0 300 ' + height} aria-hidden="true">
          {targets.map(t => t.bands.map(({ from, to, width, plugin, count }) =>
            <path key={t.name + plugin} d={`M0 ${from} C120 ${from} 180 ${to} 300 ${to}`}
              stroke={t.color} strokeWidth={width} fill="none" className="cursor-pointer transition-opacity hover:opacity-100"
              onClick={() => openSource(t.name, plugin)}
              opacity={!focus ? 0.6 : [plugin, t.name].includes(focus) ? 0.95 : 0.08}>
              <title>{plugins.find(p => p.id === plugin)?.name + ' · ' + t.name + ' · ' + count + (count === 1 ? ' method' : ' methods')}</title>
            </path>))}
        </svg>
        <div className="relative">
          {targets.map(t => <button key={t.name} onClick={() => openSource(t.name)} {...events(t.name)}
            className="absolute flex w-full -translate-y-1/2 items-center justify-between rounded-r-md border-l-4 px-2 text-[13px] font-semibold transition hover:brightness-95"
            style={{ top: t.center, minHeight: Math.max(36, t.size), borderColor: t.color, backgroundColor: t.color + '0e',
              opacity: !focus || focus === t.name || t.links.some(l => l.plugin === focus) ? 1 : 0.45 }}>
            {t.name}<span className="tabular-nums" style={{ color: t.color }}>{t.links.find(l => l.plugin === focus)?.count ?? t.count}</span>
          </button>)}
        </div>
      </div>
      <div className="divide-y divide-slate-100 @[32rem]/map:hidden">
        {targets.map(t => <button key={t.name} className="flex w-full items-center gap-2 py-3" onClick={() => openSource(t.name)}>
          <SourceMark name={t.name} />
          <span className="ml-auto text-xs text-slate-600">{t.count} {t.count === 1 ? 'method' : 'methods'}</span>
          <ChevronRightIcon className="size-4 text-slate-400" />
        </button>)}
      </div>
      <p className="mt-3 text-xs leading-5 text-slate-600">
        <span className="hidden @[32rem]/map:inline">Wider bands represent more methods. Select a band to inspect the connection. </span>
        Select a source to browse its methods.
      </p>
    </>}
  </section>;
}
