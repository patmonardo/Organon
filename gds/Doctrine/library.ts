import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const gds = fileURLToPath(new URL('../', import.meta.url));
export const index = '/Doctrine/INDEX.md';
const name = 'dataset_directory';
export const example = '/examples/' + name + '.rs';
export const fixture = '/fixtures/' + name.replace('_', '/') + '/README.md';
export const dataset = join(gds, dirname(fixture));
export const exemplar = '/Doctrine/EXEMPLARS/dataset/000-open-a-dataset.md';
export const types = '/schemas/Field';
export const typeRoute = /^\/(schemas|models)(\/|$)/;
export const results = '/results/' + name;
const folders = ['ORGANON', 'EXEMPLARS', 'REFERENCES', ''];

// Only Doctrine texts and the three sources linked from the Organon guide.
export function documents() {
  const paths = new Set([
    '/doc/ABSOLUTE-IDEA.md',
    example,
    fixture,
  ]);
  for (const name of folders) {
    const folder = join(gds, 'Doctrine', name);
    for (const file of readdirSync(folder, { recursive: !!name, withFileTypes: true })) {
      if (file.isFile() && file.name.endsWith('.md')) {
        paths.add('/' + relative(gds, join(file.parentPath, file.name)).replaceAll('\\', '/'));
      }
    }
  }
  return paths;
}

export function readDocument(path: string) {
  return readFileSync(join(gds, path), 'utf8');
}

export function guide(text: string) {
  const section = text.split(/^## /m).find(part => part.split('\n')[0].trim() === 'Organon');
  if (!section) throw new Error('Missing Organon section in INDEX.md');
  return section.slice('Organon'.length).trimStart();
}

export function category(path: string) {
  const parts = path.split('/');
  if (parts[1] !== 'Doctrine') return '/';
  if (parts.length === 3) return '/notes';
  return '/' + parts[2].toLowerCase() + (parts.length > 4 ? '/' + parts[3] : '');
}

export function listings(paths: Set<string>, folder: string, query: string) {
  const results = [];
  for (const path of [...paths].sort()) {
    if (!path.startsWith('/Doctrine/')) continue;
    const group = category(path);
    if (folder !== '/' && group !== folder && !group.startsWith(folder + '/')) continue;
    const text = readDocument(path);
    if (query && !(path + '\n' + text).toLowerCase().includes(query.toLowerCase())) continue;
    const title = text.match(/^# (.+)/m)?.[1] ?? path.split('/').at(-1)!;
    results.push({ path, title, group });
  }
  return results.sort((a, b) => a.group.localeCompare(b.group));
}
