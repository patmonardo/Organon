import type { Registry } from './index';
import { methodHref } from './entries';

type Kind = 'Plugin' | 'Component' | 'Method';
type Category = Kind | 'Dot' | 'Member' | 'Entry' | 'Claim' | 'Relation' | 'Destination' | 'Link';
type Features = Record<string, string>;
type Symbol = { category: Category; features: Features };
export type Rule = { head: Symbol; children: [Symbol] | [Symbol, Symbol] };
export type Lexeme = { symbol: Symbol; token: string; href?: string };
export type Strategy = 'Bottom up' | 'Top down';
export type Edge = Symbol & { start: number; end: number; rule: string; children: Edge[] };
export const symbol = (category: Category, features: Features = {}): Symbol => ({ category, features });
const owner = { OWNER: '?p' };
const local = { OWNER: '?p', NAME: '?n' };
const qualified = { ...local, KIND: '?k' };

// A flat FeatureGrammar. Variables are scoped to a single production.
// The same productions drive both Studio charts and the Kernel FCFG reader.
const rules: Rule[] = [
  { head: symbol('Entry', { ...owner, KIND: 'Plugin', NAME: '?p' }), children: [symbol('Plugin', owner)] },
  { head: symbol('Entry', qualified), children: [symbol('Plugin', owner), symbol('Member', qualified)] },
  ...(['Component', 'Method'] as const).map((kind): Rule => ({
    head: symbol('Member', { ...local, KIND: kind }), children: [symbol('Dot'), symbol(kind, local)],
  })),
];

export function directoryLexicon(registry: Registry): Lexeme[] {
  const words: Lexeme[] = [{ symbol: symbol('Dot'), token: '.' }];
  for (const plugin of registry) {
    const OWNER = plugin.id;
    words.push({ symbol: symbol('Plugin', { OWNER }), token: OWNER, href: plugin.href });
    for (const child of plugin.components) {
      words.push({ symbol: symbol('Component', { OWNER, NAME: child.id }), token: child.id, href: child.href });
    }
    for (const method of plugin.methods) {
      words.push({ symbol: symbol('Method', { OWNER, NAME: method.name }), token: method.name, href: methodHref(method.id) });
    }
  }
  return words;
}

function print({ category, features }: Symbol) {
  const pairs = Object.entries(features).map(([key, value]) => key + '=' + value);
  return category + (pairs.length ? '[' + pairs.join(',') + ']' : '');
}
export const production = (rule: Rule) => print(rule.head) + ' -> ' + rule.children.map(print).join(' ');
const terminal = (word: Lexeme) => print(word.symbol) + " -> '" + word.token + "'";

export function grammarProgram(words: Lexeme[], text: string) {
  // Keep every separator. A malformed name must never be repaired by the lexer.
  const tokens: string[] = text.match(/[a-zA-Z0-9_]+|[^a-zA-Z0-9_]/gu) ?? [];
  return { grammar: [...rules.map(production), ...words.map(terminal)].join('\n'), tokens };
}

type Conflict = { expected: string; actual: string };
function unify(rule: Rule, children: Edge[], conflicts: Conflict[]) {
  const bindings = new Map<string, string>();
  for (const [i, child] of children.entries()) {
    for (const [key, term] of Object.entries(rule.children[i].features)) {
      const value = child.features[key];
      const expected = term.startsWith('?') ? bindings.get(term) : term;
      if (value === undefined) return;
      if (expected !== undefined && expected !== value) {
        conflicts.push({ expected, actual: value });
        return;
      }
      bindings.set(term, value);
    }
  }
  return Object.fromEntries(Object.entries(rule.head.features).map(([key, term]) =>
    [key, term.startsWith('?') ? bindings.get(term)! : term]));
}

export function parseName(words: Lexeme[], text: string, strategy: Strategy) {
  const { tokens } = grammarProgram(words, text);
  const chart = parseTriple(rules, words, tokens, strategy);
  const result = chart.readings.length === 1 ? chart.readings[0].features : undefined;
  const target = result && words.find(w => w.symbol.category === result.KIND &&
    w.symbol.features.OWNER === result.OWNER && w.token === result.NAME);
  const unknown = tokens.filter(token => !words.some(w => w.token === token));
  return { ...chart, target, unknown };
}

// Both studies have at most three terminals. The first production names the start category.
export function parseTriple(rules: Rule[], words: Lexeme[], tokens: string[], strategy: Strategy) {
  const chart = new Map<string, Edge[]>();
  const edges: Edge[] = [];
  const conflicts: Conflict[] = [];
  const length = tokens.length;

  // Each cell retains all competing derivations. The grammar has no unary cycles.
  function cell(category: Category, start: number, end: number): Edge[] {
    const key = [category, start, end].join('/');
    const saved = chart.get(key);
    if (saved) return saved;
    const found: Edge[] = [];
    chart.set(key, found);
    if (end === start + 1) for (const word of words) {
      if (word.token === tokens[start] && word.symbol.category === category) {
        found.push({ ...word.symbol, start, end, rule: terminal(word), children: [] });
      }
    }
    for (const rule of rules) {
      if (rule.head.category !== category) continue;
      const [left, right] = rule.children;
      function combine(children: Edge[]) {
        const features = unify(rule, children, conflicts);
        if (features) found.push({ category, features, start, end, rule: production(rule), children });
      }
      if (!right) for (const child of cell(left.category, start, end)) combine([child]);
      else for (let split = start + 1; split < end; split++) {
        for (const a of cell(left.category, start, split)) {
          for (const b of cell(right.category, split, end)) combine([a, b]);
        }
      }
    }
    edges.push(...found);
    return found;
  }

  // The longest production sequence covers three terminals.
  const bounded = length > 0 && length <= 3;
  if (bounded && strategy === 'Bottom up') {
    const categories = new Set([...words.map(w => w.symbol.category), ...rules.map(r => r.head.category)]);
    for (let width = 1; width <= length; width++) for (let i = 0; i + width <= length; i++) {
      for (const category of categories) {
        cell(category, i, i + width);
      }
    }
  }
  // Top down fills just the cells demanded by the full-span start category.
  const readings = bounded ? cell(rules[0].head.category, 0, length) : [];
  return { tokens, edges, readings, conflicts, cells: chart.size };
}
