import {
  CircleStackIcon, CommandLineIcon, CubeTransparentIcon, ShareIcon, Square3Stack3DIcon,
} from '@heroicons/react/24/outline';
import type { CatalogEntry } from '@/schema/catalog';
import type { Catalog } from '@/model/catalog';
import { directApis } from '../../schema/studio';

export const groups = ['All', 'Algorithms', 'Analytic', 'Synthetic', 'Frame Components', 'Resources'] as const;
export const badges = {
  Algorithms: [ShareIcon, 'bg-blue-50 text-blue-700'],
  Analytic: [CommandLineIcon, 'bg-teal-50 text-teal-700'],
  Synthetic: [Square3Stack3DIcon, 'bg-violet-50 text-violet-700'],
  'Frame Components': [CubeTransparentIcon, 'bg-amber-50 text-amber-800'],
  Resources: [CircleStackIcon, 'bg-slate-100 text-slate-700'],
} as const;
export const eyebrow = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em]';
export const action = 'inline-flex items-center gap-1.5 text-sm font-medium text-blue-700 hover:underline';

export function group(row: CatalogEntry): keyof typeof badges {
  if (row.type === 'component') return 'Frame Components';
  if (row.type !== 'operation') return 'Resources';
  return row.kind === 'algorithm' ? 'Algorithms' : row.intension === 'analytic' ? 'Analytic' : 'Synthetic';
}

export function datasetStatus(row: Extract<CatalogEntry, { type: 'dataset' }>) {
  switch (row.fileStatus) {
    case 'present': return 'File present';
    case 'missing': return 'File missing';
    default: return 'File unchecked';
  }
}

export function category(row: CatalogEntry) {
  switch (row.type) {
    case 'operation': return row.kind === 'algorithm' ? 'Algorithm' : group(row) + ' operation';
    case 'component': return row.frame;
    case 'dataset': return 'Dataset · ' + datasetStatus(row);
    case 'graph': return 'GraphStore';
    case 'recipe': return 'Training recipe';
    case 'model': return 'Trained Model';
  }
}

export function searchText(row: CatalogEntry, purposes: Catalog['purposes']) {
  const terms = [row.name, category(row)];
  if (row.type === 'operation') {
    terms.push(row.operator, ...row.modes, purposes[row.name], ...Object.keys(row.defaults ?? {}));
  } else if (row.type === 'component') {
    for (const table of row.tables) terms.push(table.name, ...table.columns.map(([name]) => name));
  } else if (row.type === 'dataset') terms.push(row.format);
  else if (row.type !== 'graph') terms.push(row.family);
  return terms.join(' ').toLowerCase();
}

export type Directory = ReturnType<typeof import('../../data/pinakes/methods').methodCatalog>;
export type Member = Directory['methods'][number];
export type Plugin = Directory['plugins'][number];

export function directorySources(methods: Member[]) {
  return [...new Set(methods.map(m => m.source))].map(name => {
    const members = methods.filter(m => m.source === name);
    const owners = [...new Set(members.map(m => m.plugin))];
    return { name, count: members.length, links: owners.map(plugin => ({
      plugin, count: members.filter(m => m.plugin === plugin).length,
    })) };
  });
}

export function relatedMethods(methods: Member[], selected: Member) {
  const others = methods.filter(m => m !== selected);
  return {
    peers: others.filter(m => m.name === selected.name),
    contracts: selected.contracts.map(({ api, model }) => ({
      api, model, shared: others.filter(m => m.contracts.some(c => c.model === model)),
    })),
  };
}

export function methodGroups(methods: Member[]) {
  const counts = new Map<string, number>();
  for (const { contracts } of methods) for (const { model } of contracts) {
    counts.set(model, (counts.get(model) ?? 0) + 1);
  }
  return [
    { id: 'all', label: 'All methods', items: methods },
    ...Object.entries(directApis).map(([id, label]) => ({
      id, label, items: methods.filter(m => m.contracts.some(c => c.api === label)),
    })),
    { id: 'shared', label: 'Shared contracts', items: methods.filter(m => m.contracts.some(c => counts.get(c.model)! > 1)) },
  ];
}

export function findMethods(methods: Member[], query: string, source: string) {
  const words = query.toLowerCase().trim().split(/\s+/);
  return methods.filter(m => {
    if (source && m.source !== source) return false;
    const text = [m.id, m.path, m.title, m.description, m.source,
      ...m.contracts.flatMap(c => [c.api, c.model])].join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
}
