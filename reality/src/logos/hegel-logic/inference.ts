import { readFile, readdir } from 'node:fs/promises';
import { posix, resolve } from 'node:path';

type Sources = Map<string, string[]>;

// Only files discovered under the three spheres may be cited or selected.
export async function readHegel(directory: string) {
  const sources: Sources = new Map();
  const books = new Map<string, string>();
  async function visit(folder: string) {
    const dir = resolve(/* turbopackIgnore: true */ directory, folder);
    const files = await readdir(/* turbopackIgnore: true */ dir, { withFileTypes: true });
    await Promise.all(files.map(async file => {
      const path = posix.join(folder, file.name);
      if (file.isDirectory() && /^[a-z-]+$/.test(file.name)) return visit(path);
      if (!file.isFile() || !/^(?:[A-Z-]+-WORKBOOK\.md|[a-z-]+\.txt)$/.test(file.name)) return;
      const text = (await readFile(/* turbopackIgnore: true */ resolve(/* turbopackIgnore: true */ dir, file.name), 'utf8')).replaceAll('\r', '');
      if (path.endsWith('.txt')) sources.set(path, text.split('\n'));
      else books.set(path, text);
    }));
  }
  const spheres = ['being', 'essence', 'concept'];
  await Promise.all(spheres.map(visit));
  const studies = spheres.flatMap(s => [...books.keys()].filter(p => p.startsWith(s + '/')).sort())
    .map(path => readStudy(path, books, sources));
  const entries = studies.flatMap(s => s.entries);
  if (new Set(entries.map(e => e.id)).size !== entries.length) throw new SyntaxError('Ambiguous Part entry.');
  const claims = entries.flatMap(e => e.claims.map(c => c.id));
  if (new Set(claims).size !== claims.length) throw new SyntaxError('Ambiguous Part claim.');
  const relations = entries.flatMap(e => e.relations);
  return { studies, sources, books, entries, relations };
}

function required(text: string, pattern: RegExp, path: string) {
  const value = text.match(pattern)?.[1];
  if (!value) throw new SyntaxError('Missing Workbook field in ' + path + ' near ' + text.slice(0, 48));
  return value;
}

export function readStudy(path: string, books: Map<string, string>, sources: Sources) {
  const text = books.get(path)!;
  const local = (file: string) => posix.join(posix.dirname(path), file);
  function span(name: string, start: number, end: number) {
    const file = local(name);
    const lines = sources.get(file);
    if (!lines || start < 1 || end < start || end > lines.length || !lines.slice(start - 1, end).join('').trim()) {
      throw new SyntaxError('Invalid passage in ' + path + ' at ' + name + ' ' + start + '–' + end);
    }
    return { file, start, end };
  }

  const annotation = required(text, /^> \*\*Inference study\*\* · Organon · `review_pending`\n>\n> ([\s\S]+?)\n\n/m, path);
  const [prompt, reading, test, references] = annotation.split('\n>\n> ');
  const question = required(prompt, /^\*\*(.+)\*\*$/, path);
  const exercise = required(test, /^\*\*Test in experience\*\* — (.+)$/, path);
  const links = Array.from(references.matchAll(/\[([^\]]+)\]\(([^)]+)\)/g), ([, label, href]) => ({ label, href }));
  const passages = ['Ground', 'Development'].map((label, i) => {
    const match = links[i]?.href.match(/^([a-z/-]+\.txt)#L(\d+)-L(\d+)$/);
    if (!match || links[i].label !== label) throw new SyntaxError('Missing ' + label + ' in ' + path);
    return { label, ...span(match[1], Number(match[2]), Number(match[3])) };
  });
  const related = links.slice(2).map(({ label, href }) => {
    if (!books.has(local(href))) throw new SyntaxError('Broken study link in ' + path + ' to ' + href);
    return { label, path: local(href) };
  });
  if (!reading || !related.length) throw new SyntaxError('Incomplete inference study in ' + path);

  // Part entries use numbered evidence. Chapter Forms have their own reader.
  const blocks = path.includes('-PART-') ? text.split(/^### Entry (?!\(Topic\))/m).slice(1) : [];
  const entries = blocks.map(block => {
    const id = required(block, /^(\S+) — /, path);
    const file = required(block, /^- sourceFile: `([a-z-]+\.txt)`$/m, id);
    const range = span(file, Number(required(block, /^- lineStart: (\d+)/m, id)), Number(required(block, /^- lineEnd: (\d+)/m, id)));
    const claims = block.split(/^- c\d+\. id: /m).slice(1).map(part => {
      const claim = required(part, /^(\S+)/, id);
      const citations = required(part, /^  - evidence:\n((?:    - .+\n)+)/m, claim);
      const evidence = citations.trim().split('\n').map(line => {
        const m = line.trim().match(/^- \[(?:([\w-]+\.txt):)?(\d+)(?:[-–](\d+))?\] (.+)$/);
        if (!m) throw new SyntaxError('Invalid citation in ' + claim);
        return { ...span(m[1] ?? file, Number(m[2]), Number(m[3] ?? m[2])), note: m[4] };
      });
      return { id: claim, subject: required(part, /^  - subject: (.+)/m, claim),
        predicate: required(part, /^  - predicate: (.+)/m, claim), object: required(part, /^  - object: (.+)/m, claim), evidence };
    });
    const relations = block.split(/^- (?=r\d+\. type: )/m).slice(1).map(part => {
      const ids = (pattern: RegExp) => {
        const list = required(part, pattern, id);
        if (list === 'pending_cross_workbook') return [];
        return list.slice(1, -1).replaceAll('`', '').split(',').map(s => s.trim())
          .filter(value => value && !/^pending(_local|_cross_workbook)?$/.test(value));
      };
      return { id: id + '/' + required(part, /^(r\d+)\./, id), type: required(part, /type: (\S+)/, id),
        from: ids(/^  - sourceClaimIds: (.+)/m), to: ids(/^  - targetClaimIds: (.+)/m),
        target: required(part, /^  - targetEntryId: (.+)/m, id), note: required(part, /^  - note: (.+)/m, id) };
    });
    if (!claims.length) throw new SyntaxError('Missing claims in ' + id);
    return { id, title: required(block, / — (.+)/, id), range, claims, relations };
  });
  return { path, question, reading, exercise, passages, related, entries };
}

export function selectStudy(corpus: Awaited<ReturnType<typeof readHegel>>, path: string) {
  const book = corpus.studies.find(s => s.path === path);
  if (!book) return null;
  const files = new Set([...book.passages, ...book.entries.flatMap(e => [e.range, ...e.claims.flatMap(c => c.evidence)])].map(p => p.file));
  const claims = new Set(book.entries.flatMap(e => e.claims.map(c => c.id)));
  const relations = corpus.relations.filter(r => [...r.from, ...r.to].some(id => claims.has(id)));
  return { book, relations, markdown: corpus.books.get(path)!, index: corpus.studies.map(({ path, question }) => ({ path, question })),
    sources: Object.fromEntries([...files].map(file => [file, corpus.sources.get(file)!])) };
}
export type InferenceStudy = NonNullable<ReturnType<typeof selectStudy>>;
