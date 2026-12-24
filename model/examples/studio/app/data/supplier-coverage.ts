// A finite relation over Studio's seed suppliers. Product assignments are
// illustrative, independent of the editable Prisma records.
import { suppliers } from '../../suppliers';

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
