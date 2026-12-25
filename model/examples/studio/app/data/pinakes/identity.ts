// A finite SML fragment shared by the Directory, Hub and integer studies.
// The RSX image groups retain the inverse images as evidence for the count.
export type Projections<T> = Record<string, (item: T) => string>;
type Image = readonly ['image', string, 'P'];

export function readImage(source: string): Image {
  const match = /^([a-zA-Z_]\w*)\s*\[\s*P\s*\]$/.exec(source.trim());
  if (!match) throw new Error('Use a projection of P such as hub[P].');
  return ['image', match[1], 'P'];
}

export function runImage<T>(term: Image, domain: readonly T[], identity: (item: T) => string,
  projections: Projections<T>) {
  const [, name] = term;
  if (!Object.hasOwn(projections, name)) throw new Error('Unknown projection ' + name);
  const seen = new Set<string>();
  const groups = new Map<string, T[]>();
  for (const item of domain) {
    const id = identity(item);
    if (seen.has(id)) throw new Error('Repeated domain identity ' + id);
    seen.add(id);
    const value = projections[name](item);
    const group = groups.get(value);
    if (group) group.push(item);
    else groups.set(value, [item]);
  }
  return [...groups].sort((a, b) => b[1].length - a[1].length);
}
