import type { Design } from '../../data/metaframe/sml';

export type CaseSelection = {
  row: Design['samples'][number] | undefined;
  choose: (input: number) => void;
};

// The parent keeps the input across perspectives. Always read the values from
// the current Design, even when the new bounds exclude that input.
export function ClaimCase({ design, row, choose }: CaseSelection & { design: Design }) {
  if (!row) return <p role="status">No integer from −6 to 12 meets these bounds.</p>;
  return <div className="flex flex-wrap items-center gap-4 rounded-lg bg-slate-50 p-4 text-sm">
    <label className="flex items-center gap-2 font-semibold">
      {design.name} =
      <select aria-label="Claim input" value={row.x} onChange={event => choose(Number(event.target.value))}
        className="rounded-lg border-slate-300 py-1 text-sm">
        {design.samples.map(sample => <option key={sample.x} value={sample.x}>{sample.x}</option>)}
      </select>
    </label>
    <div role="status" className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1">
      <span>Left <strong>{row.left}</strong></span>
      <span>Right <strong>{row.right}</strong></span>
      <strong className={row.matches ? 'text-teal-800' : 'text-amber-900'}>
        {row.matches ? 'Equal at this input' : 'Counterexample at this input'}
      </strong>
    </div>
  </div>;
}
