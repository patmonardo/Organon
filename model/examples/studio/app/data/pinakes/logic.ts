import { parseTriple, symbol, type Lexeme, type Rule } from './grammar';

// Read the chapter-level TopicMaps. The workbook owns claims and review status.
// The proposed Form is a projection keyed by its entry, never an approved judgment.
export const chapterRoot = 'reality/src/logos/hegel-logic';
export const spheres = {
  being: ['quality', 'quantity', 'measure'],
  essence: ['reflection', 'appearance', 'actuality'],
  concept: ['subject', 'object', 'idea'],
};

// The executable productions are also the compiler Form that Catalog displays.
// A Link resolves the cited sets of claims, without asserting pairwise entailments.
const compiler = {
  id: 'logic.compiler',
  name: 'Logic Compiler',
  rules: [
    {
      head: symbol('Link', { FROM: '?s', TYPE: '?r', TO: '?t' }),
      children: [
        symbol('Claim', { TOPIC: '?a', IDS: '?s' }),
        symbol('Destination', { SOURCE: '?a', FROM: '?s', TYPE: '?r', TO: '?t' }),
      ],
    },
    {
      head: symbol('Destination', { SOURCE: '?a', FROM: '?s', TYPE: '?r', TO: '?t' }),
      children: [
        symbol('Relation', { SOURCE: '?a', FROM: '?s', TYPE: '?r', TARGET: '?b', TO: '?t' }),
        symbol('Claim', { TOPIC: '?b', IDS: '?t' }),
      ],
    },
  ] satisfies Rule[],
};

function field(block: string, pattern: RegExp) {
  const match = block.match(pattern);
  if (!match) throw new SyntaxError('Unexpected chapter workbook field near ' + block.slice(0, 45));
  return match[1];
}

function ids(text: string) {
  const values = Array.from(text.matchAll(/`([\w-]+)`/g), m => m[1]);
  if (!values.length || new Set(values).size !== values.length) throw new SyntaxError('Invalid claim references.');
  return values;
}

export function readWorkbook(path: string, markdown: string) {
  const text = markdown.replaceAll('\r', '');
  if (!/^Authority: source-guided, distillation-assisted$/m.test(text)) return [];
  const book = field(text, /^# (.+) Workbook$/m);
  const entries = text.split(/^### Entry /m).slice(1);
  if (!entries.length) throw new SyntaxError('No entries in ' + path);
  return entries.map(block => {
    const id = field(block, /^(\S+) — /);
    const title = field(block, / — (.+)/).replaceAll('`', '').replace(/^[^:]+: /, '');
    const claims = block.split(/^- c\d+\. id: /m).slice(1).map(part => {
      const evidence = Array.from(part.matchAll(/^    - `([a-z/-]+\.txt):(\d+)-(\d+)`$/gm),
        ([, file, a, b]) => ({ file, start: Number(a), end: Number(b) }));
      if (!evidence.length) throw new SyntaxError('Missing evidence in ' + id);
      return {
        id: field(part, /^(\S+)/), subject: field(part, /- subject: (.+)/),
        predicate: field(part, /- predicate: (.+)/), object: field(part, /- object: (.+)/), evidence,
      };
    });
    const relations = block.split(/^- (?=r\d+\. type: )/m).slice(1).map(part => {
      const to = field(part, /- targetClaimIds: (.+)/);
      return {
        id: field(part, /^(r\d+)\./), type: field(part, /type: (\w+)/),
        target: field(part, /- targetEntryId: (\S+)/), workbook: field(part, /- targetWorkbook: `(.+)`/),
        note: field(part, /- note: (.+)/), from: ids(field(part, /- sourceClaimIds: (.+)/)),
        to: to === 'pending_cross_workbook' ? null : ids(to),
      };
    });
    if (!relations.length || !claims.length) throw new SyntaxError('Incomplete chapter entry ' + id);
    return {
      id, title, path, book, claims, relations, summary: field(block, /^- summary: (.+)/m).replaceAll('`', ''),
      review: field(block, /Review outcome:\n\n- (\w+)/),
    };
  });
}

export type LogicalForm = ReturnType<typeof readWorkbook>[number];
export type Relation = LogicalForm['relations'][number];

export function formRepository(forms: LogicalForm[]) {
  const claims = forms.flatMap(form => form.claims.map(c => c.id));
  if (!forms.length || new Set(forms.map(f => f.id)).size !== forms.length || new Set(claims).size !== claims.length) {
    throw new SyntaxError('The Form repository needs distinct entry and claim identities.');
  }
  return { forms, compiler };
}

export type FormRepository = ReturnType<typeof formRepository>;
export type LogicStudy = {
  repository: FormRepository; selected: string; sources: Record<string, string[]>; initialRelation?: string;
} | { repository: null; error: string };

export function compileRelation(repo: FormRepository, form: LogicalForm, relation: Relation, proposed = relation.to) {
  const { from, target, to, type, workbook } = relation;
  const destination = repo.forms.find(f => f.id === target);
  const sourceIds = from.join(' '), targetIds = proposed?.join(' ') ?? '';
  const words: Lexeme[] = [];
  function bind(owner: LogicalForm, refs: string[]) {
    if (refs.length && refs.every(id => owner.claims.some(c => c.id === id))) {
      words.push({ token: refs.join(' '), symbol: symbol('Claim', { TOPIC: owner.id, IDS: refs.join(' ') }) });
    }
  }
  bind(form, from);
  if (to) words.push({ token: type, symbol: symbol('Relation', {
    SOURCE: form.id, FROM: sourceIds, TYPE: type, TARGET: target, TO: to.join(' '),
  }) });
  const path = new URL(workbook, 'https://studio.local/' + form.path).pathname.slice(1);
  if (destination?.path === path && proposed) bind(destination, proposed);
  const chart = parseTriple(repo.compiler.rules, words, [sourceIds, type, targetIds], 'Bottom up');
  const binding = chart.readings.length === 1 ? chart.readings[0].features : null;
  const status: 'Resolved' | 'Pending' | 'Rejected' = !to ? 'Pending' : !binding ? 'Rejected' : 'Resolved';
  const candidate = binding && {
    from: binding.FROM.split(' '), relation: binding.TYPE, to: binding.TO.split(' '),
    compiler: repo.compiler.id, source: form.id + '/' + relation.id,
    review: form.review, warrant: 'unestablished' as const,
  };
  const missing = [...from.filter(id => !form.claims.some(c => c.id === id)),
    ...(proposed ?? []).filter(id => !destination?.claims.some(c => c.id === id))];
  const reason = !to ? 'The Workbook leaves the target claims pending across Workbooks.'
    : !destination || destination.path !== path ? 'The named Workbook does not supply this entry.'
    : missing.length ? 'Missing claim · ' + missing.join(', ')
    : !binding ? 'The proposed claims differ from the IDs required by this relation.'
    : 'Both entries own the cited claims. The target Workbook agrees.';
  return { chart, status, candidate, destination, reason };
}
