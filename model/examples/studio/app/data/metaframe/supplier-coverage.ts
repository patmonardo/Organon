import * as MF from '@sdk/sdsl/metaframe';
import { suppliers } from '../../../suppliers';

// A finite relation over Studio's seed suppliers. Product assignments are
// illustrative, independent of the editable Prisma records.
const offers = {
  alder: ['Paper', 'Envelopes'],
  birch: ['Notebooks', 'Folders'],
  cedar: ['Labels', 'Envelopes'],
  delta: ['Paper', 'Folders', 'Labels'],
  elm: ['Notebooks', 'Paper'],
  fir: ['Boxes', 'Labels'],
};
export const directory = suppliers.store.initial.map(({ id, name }) => {
  const products = offers[id as keyof typeof offers];
  if (!products) throw new Error('Missing sample offers for ' + id);
  return { id, name, products };
});
export const links = directory.flatMap(({ id, products }) => products.map(product => ({ supplier: id, product })));
export const catalog = [...new Set(links.map(link => link.product))].sort();

export function coverage(active: readonly string[]) {
  const products = catalog.map(product => {
    const sources = directory.filter(s => s.products.includes(product));
    return { product, sources: sources.filter(s => active.includes(s.id)) };
  });
  const gaps = products.filter(p => !p.sources.length).map(p => p.product);
  const candidates = directory.flatMap(s => {
    const fills = s.products.filter(p => gaps.includes(p));
    return fills.length ? [{ ...s, fills }] : [];
  }).sort((a, b) => b.fills.length - a.fills.length);
  return { products, gaps, candidates };
}

export const initial = ['alder', 'birch', 'cedar'];

export function coverageProgram(input: 'supplier' | 'product', selected: ReadonlySet<string>) {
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
  const covered = await run(coverageProgram('supplier', new Set(active)));
  const missing = catalog.filter(product => !covered.image.values.includes(product));
  const backups = await run(coverageProgram('product', new Set(missing)));
  const preview = coverage(active);
  const same = (a: string[], b: string[]) => a.length === b.length && b.every(v => a.includes(v));
  if (!same(covered.image.values, catalog.filter(p => !preview.gaps.includes(p))) ||
      !same(backups.image.values, preview.candidates.map(s => s.id))) {
    throw new Error('The Kernel and Studio disagree on coverage or replacement suppliers.');
  }
  return { covered, backups };
}
