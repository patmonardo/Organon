import Link from 'next/link';
import { ArrowUpRightIcon } from '@heroicons/react/24/outline';
import type { Algorithm, Step } from '@data/schema/algorithms';

const defaults: Record<string, object> = {
  pagerank: { maxIterations: 50 }, bfs: { sourceNode: 0 }, dfs: { sourceNode: 0 },
  dijkstra: { sourceNode: 0, targetNodes: [2] },
};
const labels: Record<string, string> = {
  pagerank: 'PageRank', wcc: 'Weakly connected components', scc: 'Strongly connected components',
  bfs: 'Breadth-first search', dfs: 'Depth-first search', astar: 'A*', fastrp: 'FastRP', hits: 'HITS',
};
const field = 'w-full rounded-lg border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 disabled:bg-slate-50';

export function makeStep(algorithm: Algorithm, mode = algorithm.modes.find(m => m !== 'mutate') ?? algorithm.modes[0]): Step {
  const config = { ...defaults[algorithm.name], ...(mode === 'mutate' ? { mutateProperty: algorithm.name === 'pagerank' ? 'rank' : algorithm.name } : {}) };
  return { name: algorithm.name, mode, settings: JSON.stringify(config, null, 2) };
}

function changeMode(step: Step, mode: Step['mode']): Step {
  if (step.mode === 'mutate' || mode === 'mutate') {
    try {
      const config = JSON.parse(step.settings);
      if (config && typeof config === 'object' && !Array.isArray(config)) {
        if (mode === 'mutate') config.mutateProperty ??= step.name === 'pagerank' ? 'rank' : step.name;
        else delete config.mutateProperty;
        return { ...step, mode, settings: JSON.stringify(config, null, 2) };
      }
    } catch {
      // Keep unfinished JSON so the user can continue editing.
    }
  }
  return { ...step, mode };
}

export function AlgorithmFields({ step, options, update, purpose, number, used = [] }: {
  step: Step; options: Algorithm[]; update: (step: Step) => void;
  purpose?: string; number?: number; used?: Step[];
}) {
  const current = options.find(a => a.name === step.name)!;
  const suffix = number ? ' ' + number : '';
  return <div className="space-y-3">
    <label className="block text-sm font-medium">Algorithm
      <select aria-label={'Algorithm' + suffix} className={field+' mt-1.5'} value={step.name} onChange={e => update(makeStep(options.find(a => a.name === e.target.value)!))}>
        {options.map(a => <option key={a.name} value={a.name}
          disabled={a !== current && used.some(s => s.name === a.name)}>
          {labels[a.name] ?? a.name.replaceAll('_',' ')}
        </option>)}
      </select>
    </label>
    <div className="text-sm leading-5 text-slate-600">
      {purpose && <p className="mb-1">{purpose}</p>}
      <Link href={'/doctrine/shell?component=' + step.name} target="_blank" rel="noopener"
        className="inline-flex items-center gap-1 font-medium text-blue-700 hover:underline">
        Shell manual · {step.name} <ArrowUpRightIcon className="size-4" /><span className="sr-only"> (new tab)</span>
      </Link>
    </div>
    <label className="block text-sm font-medium">Mode
      <select aria-label={'Mode' + suffix} value={step.mode} className={field+' mt-1.5'} onChange={e => {
        const mode = e.target.value as Step['mode'];
        update(changeMode(step, mode));
      }}>
        {current.modes.map(mode => <option key={mode}>{mode}</option>)}
      </select>
    </label>
    <label className="block text-sm font-medium">Settings <span className="font-normal text-slate-500">· JSON</span>
      <textarea aria-label={'Settings' + suffix} className={field+' mt-1.5 font-mono text-xs leading-5'} rows={step.settings === '{}' ? 2 : 4}
        spellCheck={false} value={step.settings} onChange={e => update({ ...step, settings: e.target.value })} />
    </label>
    {step.mode === 'mutate' && <p className="text-xs leading-5 text-slate-600">Set mutateProperty to name a property on the working graph. Changes last for this job only.</p>}
  </div>;
}
