import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';

// Reading order from KANT-WRAPUP-STUDY-MAP. The two pilots are indexes.
const families = {
  Logogenesis: ['LOGOGENESIS'],
  'General Logic': ['SUBJECTIVITY', 'CONCEPT', 'JUDGMENT', 'SYLLOGISM', 'LIFE', 'COGNITION', 'IDEA'],
  'Transcendental Logic': [
    'AESTHETIC', 'INTRO-LOGIC', 'CONCEPTS', 'DEDUCTION-TRANS-A', 'DEDUCTION-TRANS-B',
    'PRINCIPLES', 'PRINCIPLES-SYSTEM', 'PRINCIPLES-I', 'PRINCIPLES-II', 'PRINCIPLES-III',
    'PRINCIPLES-IV', 'PRINCIPLES-GROUND', 'PRINCIPLES-REFLECTION',
  ],
};

function field(text: string, pattern: RegExp) {
  const match = text.match(pattern);
  if (!match?.[1]) throw new SyntaxError('Missing Kant Workbook field near ' + text.slice(0, 68));
  return match[1];
}

function ids(text: string) {
  const values = Array.from(text.matchAll(/`([\w-]+)`/g), m => m[1]);
  if (!values.length) throw new SyntaxError('Empty Kant Workbook reference list.');
  return values;
}

function citation(value: string) {
  const match = value.match(/^`([\w-]+\.md):(\d+)-(\d+)`$/);
  if (!match) throw new SyntaxError('Malformed citation ' + value);
  return { file: match[1], start: Number(match[2]), end: Number(match[3]) };
}

export function kantEntries(markdown: string) {
  return markdown.replaceAll('\r', '').split(/^### Entry /m).slice(1).map(block => {
    const id = field(block, /^([\w-]+) [—-] /);
    const title = field(block, / [—-] (.+)/).replaceAll('`', '').replace(/^Marker /, '');
    const summaries = Array.from(block.matchAll(/^- summary: (.+)/gm), m => m[1]);
    const points = Array.from(block.matchAll(/^- (k\d+[a-z]?)\. (.+)/gm), m => ({ id: m[1], text: m[2] }));
    const claims = block.split(/^- c\d+[a-z]?\. id: /m).slice(1).map(part => {
      const evidence = field(part, /^  - evidence:\n((?:    - .+\n)+)/m).trimEnd()
        .split('\n').map(line => citation(line.slice(6)));
      return {
        id: field(part, /^(\S+)/), subject: field(part, /^  - subject: (.+)/m),
        predicate: field(part, /^  - predicate: (.+)/m), object: field(part, /^  - object: (.+)/m),
        modality: field(part, /^  - modality: (.+)/m), evidence,
      };
    });
    const relations = block.split(/^- (?=r\d+\. type: )/m).slice(1).map(part => ({
      id: field(part, /^(r\d+)\./), type: field(part, /type: (\w+)/),
      target: field(part, /^  - targetEntryId: (\S+)/m), file: field(part, /^  - targetWorkbook: `(.+)`/m),
      note: field(part, /^  - note: (.+)/m), from: ids(field(part, /^  - sourceClaimIds: (.+)/m)),
      points: ids(field(part, /^  - sourceKeyPointIds: (.+)/m)), to: ids(field(part, /^  - targetClaimIds: (.+)/m)),
    }));
    if (!summaries.length || !points.length || !claims.length) throw new SyntaxError('Incomplete Kant entry ' + id);
    const review = field(block, /Review outcome:\n\n- (\w+)/);
    const notes = Array.from(block.matchAll(/^- notes: (.+)/gm), m => m[1]);
    return { id, title, summaries, points, claims, relations, review, notes };
  });
}

type Entry = ReturnType<typeof kantEntries>[number];

function passage(ref: ReturnType<typeof citation>, documents: Map<string, string[]>) {
  const { file, start, end } = ref;
  const lines = documents.get(file);
  const kind = file.endsWith('-DISTILLATION.md') ? 'Distillation' : file.endsWith('-WORKBOOK.md') ? 'Workbook'
    : /^[A-Z]/.test(file) ? 'Study note' : 'Source';
  // Never turn a partial range into apparent evidence by truncating it.
  const text = lines && start > 0 && start <= end && end <= lines.length
    ? lines.slice(start - 1, end).join('\n') : null;
  return { ...ref, kind, text: text?.trim() ? text : null, length: lines?.length ?? null };
}

function follow(entry: Entry, relation: Entry['relations'][number], target: Entry | undefined, file?: string) {
  const missing = [
    ...relation.from.filter(id => !entry.claims.some(c => c.id === id)),
    ...relation.points.filter(id => !entry.points.some(p => p.id === id)),
    ...relation.to.filter(id => !target?.claims.some(c => c.id === id)),
  ];
  // The pilot's Deduction A/B references use lower-case stems.
  const matches = file?.toLowerCase() === relation.file.toLowerCase();
  return { ...relation, missing, title: matches && target ? target.title : null };
}

export async function readKant(directory: string) {
  const files = await readdir(/* turbopackIgnore: true */ directory, { withFileTypes: true });
  const names = new Set(files.filter(f => f.isFile() && /^[\w-]+\.md$/.test(f.name)).map(f => f.name));
  async function read(file: string) {
    if (!names.has(file)) throw new SyntaxError('Missing Kant Workbook ' + file);
    return (await readFile(/* turbopackIgnore: true */ resolve(/* turbopackIgnore: true */ directory, file), 'utf8')).replaceAll('\r', '');
  }
  const books = await Promise.all(Object.entries(families).flatMap(([family, stems]) => stems.map(async stem => {
    const file = stem + '-WORKBOOK.md';
    const text = await read(file);
    const title = field(text, /^# (.+) Workbook$/m);
    const entries = kantEntries(text);
    if (!entries.length) throw new SyntaxError('Empty Kant Workbook ' + file);
    return { family, file, title, entries };
  })));
  const entries = books.flatMap(book => book.entries.map(entry => ({ ...entry, file: book.file })));
  const byId = new Map(entries.map(e => [e.id, e]));
  const claims = entries.flatMap(e => e.claims);
  if (entries.length !== byId.size || new Set(claims.map(c => c.id)).size !== claims.length) {
    throw new SyntaxError('Duplicate Kant entry or claim ID.');
  }
  const cited = new Set(claims.flatMap(c => c.evidence.map(ref => ref.file)));
  const documents = new Map<string, string[]>();
  await Promise.all([...cited].filter(file => names.has(file)).map(async file => {
    documents.set(file, (await read(file)).replace(/\n$/, '').split('\n'));
  }));
  const readings = entries.map(entry => ({
    ...entry,
    claims: entry.claims.map(c => ({ ...c, evidence: c.evidence.map(ref => passage(ref, documents)) })),
    relations: entry.relations.map(r => {
      const target = byId.get(r.target);
      return follow(entry, r, target, target?.file);
    }),
  }));
  const index = books.map(({ entries, ...book }) => ({
    ...book, entries: entries.map(({ id, title }) => ({ id, title })),
  }));
  return { index, readings, claimCount: claims.length };
}

export type KantCorpus = Awaited<ReturnType<typeof readKant>>;
