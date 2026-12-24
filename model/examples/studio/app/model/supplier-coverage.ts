import * as MF from '@sdk/sdsl/metaframe';
import { catalog, coverage, links } from '../data/supplier-coverage';

export { coverage, directory } from '../data/supplier-coverage';
export const initial = ['alder', 'birch', 'cedar'];

function query(input: 'supplier' | 'product', selected: ReadonlySet<string>) {
  const output = input === 'supplier' ? 'product' : 'supplier';
  const predicate = input === 'supplier' ? 'active' : 'missing';
  const terms = MF.tbl_def({
    supplier: MF.str(links.map(r => r.supplier)),
    product: MF.str(links.map(r => r.product)),
    chosen: MF.bool(links.map(r => selected.has(r[input]))),
  });
  return MF.meta_frame(terms, MF.model('offers'), [
    MF.feature(predicate, MF.col('chosen').eq(true)),
  ], MF.plan().relation(input, output, predicate).project('supplier', 'product', predicate));
}

type Collect = (program: MF.Program) => Promise<{ ok: true; output: MF.Result } | { ok: false; error: unknown }>;

export async function checkCoverage(collect: Collect, active: readonly string[]) {
  async function run(program: MF.Program) {
    const reply = await collect(program);
    if (!reply.ok) throw reply.error;
    const image = reply.output.images?.[0];
    if (!image) throw new Error('The Plan returned no relation image.');
    return { program, image };
  }
  const covered = await run(query('supplier', new Set(active)));
  const missing = catalog.filter(product => !covered.image.values.includes(product));
  const backups = await run(query('product', new Set(missing)));
  const preview = coverage(active);
  const same = (a: string[], b: string[]) => a.length === b.length && b.every(v => a.includes(v));
  if (!same(covered.image.values, catalog.filter(p => !preview.gaps.includes(p))) ||
      !same(backups.image.values, preview.candidates.map(s => s.id))) {
    throw new Error('The Kernel and Studio disagree on coverage or replacement suppliers.');
  }
  return { covered, backups };
}
