import { readFile, readdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { chapterRoot, formRepository, readWorkbook, spheres, type LogicStudy } from './logic';

// Only the nine BEC folders supply books. The request selects an entry ID, never a path.
export async function logicStudy(root: string, selection?: string, initialRelation?: string): Promise<LogicStudy> {
  const folders = Object.entries(spheres).flatMap(([sphere, sections]) => sections.map(s => sphere + '/' + s));
  const directory = resolve(/* turbopackIgnore: true */ root, chapterRoot);
  const read = (path: string) => readFile(/* turbopackIgnore: true */ resolve(/* turbopackIgnore: true */ directory, path), 'utf8');
  const chapters = await Promise.all(folders.map(async folder => {
    const files = await readdir(/* turbopackIgnore: true */ resolve(/* turbopackIgnore: true */ directory, folder));
    return Promise.all(files.filter(f => /^[A-Z-]+-WORKBOOK\.md$/.test(f)).sort().map(async file => {
      const path = folder + '/' + file;
      return readWorkbook(path, await read(path));
    }));
  }));
  const repository = formRepository(chapters.flat(2));
  const form = repository.forms.find(f => f.id === (selection ?? 'hegel-ground-condition'));
  if (!form) return { repository: null, error: 'This entry is outside the current Hegel Workbooks.' };
  const files = new Set(form.claims.flatMap(c => c.evidence.map(e => e.file)));
  const sources: Record<string, string[]> = {};
  for (const file of files) {
    if (!/^([a-z-]+\/)?[a-z-]+\.txt$/.test(file)) throw new SyntaxError('Invalid source reference.');
    sources[file] = (await read(dirname(form.path) + '/' + file)).replaceAll('\r', '').split('\n');
  }
  return { repository, selected: form.id, sources, initialRelation };
}
