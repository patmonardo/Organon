import { cn } from '@sdk/graphics/lib/utils';
import type { ShellManual } from '@/model/shell';

type Guide = ShellManual['guides'][number];

function Points({ at }: { at: number[][] }) {
  return <g fill="currentColor" stroke="none">
    {at.map(([x, y]) => <circle key={x + ',' + y} cx={x} cy={y} r={3} />)}
  </g>;
}

// Schematic symbols for the pipeline selector, independent of any recorded run.
const diagrams = {
  cluster: <g className="text-cyan-300">
    <path d="M25 24 57 15 89 31 25 24" strokeDasharray="3 4" opacity=".65" />
    <path d="M12 32 18 12 33 19 24 37 12 32 33 19M49 13 62 7 70 19 54 24ZM81 33 93 19 107 29 96 41 81 33 107 29" />
    <Points at={[[12,32],[18,12],[33,19],[24,37],[49,13],[62,7],[70,19],[54,24],[81,33],[93,19],[107,29],[96,41]]} />
  </g>,
  referrals: <g className="text-amber-300">
    <path d="M22 8 57 19l-5-6m5 6-8 2M9 24h41l-6-4m6 4-6 4M22 40 57 29l-8-2m8 2-5 6M76 24h29l-6-4m6 4-6 4" />
    <circle cx="66" cy="24" r="14" opacity=".45" />
    <circle cx="66" cy="24" r="7" fill="currentColor" />
    <Points at={[[22,8],[9,24],[22,40],[108,24]]} />
  </g>,
  classify: <g className="text-violet-300">
    <path d="M9 41H111M9 41V5" opacity=".45" />
    <path d="M42 44 77 4" strokeDasharray="4 4" />
    <Points at={[[19,21],[30,31],[34,11],[41,23],[54,13],[24,13]]} />
    <g className="text-sky-200">
      {[[58,31],[70,23],[79,33],[85,13],[93,27],[104,20]].map(([x, y]) =>
        <rect key={x} x={x} y={y} width="5" height="5" />)}
    </g>
  </g>,
  documents: <g className="text-emerald-300">
    <path d="M19 12h-6v30h24v-5M19 6h17l7 7v24H19ZM36 6v8h7M25 19h12m-12 6h12m-12 6h6" />
    <path d="M43 23h26m0 0 13-13h18M69 23l13 13h18" />
    <Points at={[[69,23],[100,10],[100,36]]} />
    <circle cx="100" cy="10" r="7" />
    <circle cx="100" cy="36" r="7" />
  </g>,
  gql: <g className="text-sky-300">
    <g opacity=".5">
      <path d="M11 31 37 9l28 22 26-20 18 23M37 9l1 30 27-8 44 3" />
      <Points at={[[37,9],[38,39],[109,34]]} />
    </g>
    <path d="M11 31h47l-6-4m6 4-6 4M65 31l21-16-7 1m7-1-3 7" strokeWidth="2" />
    <Points at={[[11,31],[65,31],[91,11]]} />
    <circle cx="91" cy="11" r="8" />
  </g>,
};

export function PipelineDiagram({ id, className }: { id: Guide['id']; className: string }) {
  return <svg aria-hidden="true" viewBox="0 0 120 48" fill="none" stroke="currentColor" strokeWidth="1.5"
    strokeLinecap="round" strokeLinejoin="round" className={className}>
    {diagrams[id]}
  </svg>;
}

export function ShellPipelines({ guides, active, choose }: {
  guides: Guide[]; active?: Guide; choose: (name: string) => void;
}) {
  return <div role="group" aria-label="Pipelines"
    className="grid gap-px overflow-hidden rounded-xl border border-slate-800 bg-slate-700 sm:grid-cols-5">
    {guides.map((guide, i) => <button key={guide.id} type="button" aria-pressed={guide === active}
      onClick={() => choose(guide.calls[0].name)}
      className={cn('relative flex items-center gap-3 px-3 py-2.5 text-left text-sm font-medium text-slate-200 transition-colors focus-visible:z-10 focus-visible:outline focus-visible:-outline-offset-2 focus-visible:outline-white sm:flex-col sm:items-start sm:gap-2 sm:px-3 sm:py-4 xl:px-4',
        guide === active ? 'bg-blue-950 text-white shadow-[inset_3px_0_#67e8f9] sm:shadow-[inset_0_-3px_#67e8f9]' : 'bg-slate-900 hover:bg-slate-800')}>
      <span aria-hidden="true" className="absolute inset-0 bg-[radial-gradient(#ffffff1a_1px,transparent_1px)] bg-[size:12px_12px]" />
      <span aria-hidden="true" className={cn('shrink-0 font-mono text-xs sm:absolute sm:top-3',
        guide === active ? 'text-cyan-200' : 'text-slate-400')}>{String(i + 1).padStart(2, '0')}</span>
      <PipelineDiagram id={guide.id} className="relative w-16 shrink-0 sm:h-12 sm:w-4/5 sm:self-end" />
      <span className="relative text-balance">{guide.title}</span>
    </button>)}
  </div>;
}
