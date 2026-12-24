// Local two-reader experiment. Source is data throughout.
import { markReadings, operations, type Base, type Design } from './sets';

const shorthand = { intersection: '&', union: '|', difference: '-', symmetric: '^' };
const operators = new Map<string, Design['plan']>();
for (const key of Object.keys(operations) as Design['plan'][]) {
  operators.set(operations[key].symbol, key);
  operators.set(shorthand[key], key);
}

// The same nested lists are printed in Studio and interpreted below.
type Plan = Design['plan'];
type Term = string | ['image', 'w', Term] | [Plan, Term, Term] | ['call', string, Term, Term];

function readTerm(formula: string, line: number): Term {
  const parts = formula.match(/[a-zA-Z_]\w*|\S/g) ?? [];
  let index = 0;
  function close(expected: string) {
    if (parts[index++] !== expected) throw new Error(`Line ${line} needs a closing ${expected}.`);
  }
  function atom(): Term {
    const part = parts[index++];
    if (part === 'w' && parts[index] === '[') {
      index++;
      const input = expression();
      close(']');
      return ['image', 'w', input];
    }
    if (part && /^[a-zA-Z_]/.test(part) && parts[index] === '(') {
      index++;
      const left = expression();
      if (parts[index++] !== ',') throw new Error(`Line ${line} needs two arguments, as in ${part}(A,B).`);
      const right = expression();
      close(')');
      return ['call', part, left, right];
    }
    if (part === '(') {
      const group = expression();
      close(')');
      return group;
    }
    if (!part || !/^[a-zA-Z_]/.test(part)) throw new Error(`Line ${line} needs a set such as A or w[B].`);
    return part;
  }
  // Intersection binds first. Equal-precedence operations associate to the left.
  function expression(minimum = 1): Term {
    let left = atom();
    for (;;) {
      const plan = operators.get(parts[index]);
      const precedence = plan === 'intersection' ? 2 : 1;
      if (!plan || precedence < minimum) return left;
      index++;
      left = [plan, left, expression(precedence + 1)];
    }
  }
  const term = expression();
  if (index !== parts.length) throw new Error(`Line ${line} has an unexpected “${parts[index]}”.`);
  return term;
}

const reserved = ['A', 'B', 'w', 'image', 'lambda', ...Object.keys(operations)];

function readFunction({ text, number }: { text: string; number: number }) {
  const match = text.match(/^\(fun\s+([a-zA-Z_]\w*)\s*\(\s*([a-zA-Z_]\w*)\s*,\s*([a-zA-Z_]\w*)\s*\)\s*:=\s*(.+)\)$/);
  if (!match) throw new Error(`Line ${number} needs a function such as (fun both(x,y) := x & y).`);
  const [, name, x, y, formula] = match;
  const names = [name, x, y];
  if (new Set(names).size !== 3 || names.some(n => reserved.includes(n))) {
    throw new Error(`Line ${number} needs three distinct names for the function and its parameters. Try both(x,y).`);
  }
  return { name, x, y, number, term: readTerm(formula, number) };
}

function definition(line: string, number: number) {
  const match = line.match(/^\(define\s+([a-zA-Z_]\w*)\s*:=\s*(.+)\)$/);
  if (!match) throw new Error(`Line ${number} needs (define name := expression).`);
  const [, name, formula] = match;
  if (['A', 'B', 'w'].includes(name)) throw new Error(`Line ${number} needs a new name. ${name} is already in use.`);
  return { name, formula, number, term: readTerm(formula, number) };
}

function parseStudy(source: string) {
  const body = source.trimEnd();
  if (!body.endsWith(')')) throw new Error('Close the study with a final parenthesis.');
  const lines = body.slice(0, -1).split('\n').map((line, i) => ({ text: line.trim(), number: i + 1 }))
    .filter(line => line.text);
  if (lines.length !== 4 && lines.length !== 5) {
    throw new Error('Use separate lines for the study, mark, optional function and two definitions.');
  }
  const [title, rule] = lines;
  const fn = lines.length === 5 ? readFunction(lines[2]) : undefined;
  const [first, last] = lines.slice(-2);
  const name = title.text.match(/^\(study\s+([a-zA-Z_]\w*)$/)?.[1];
  if (!name) throw new Error('The first line needs (study followed by a name.');
  const score = rule.text.match(/^\(mark\s+score\s*(?:>=|≥)\s*([12])\)$/)?.[1];
  if (!score) throw new Error('Set the threshold with (mark score >= 1) or (mark score >= 2).');
  const minimum: Design['minimum'] = score === '1' ? 1 : 2;
  const left = definition(first.text, first.number);
  const right = definition(last.text, last.number);
  if (left.name === right.name || left.name === fn?.name || right.name === fn?.name) {
    throw new Error('Give each definition a different name.');
  }
  return { name, minimum, fn, definitions: [left, right] };
}

function printTerm(term: Term, indent = '    '): string {
  if (typeof term === 'string') return term;
  const [op, a, b] = term[0] === 'call' ? [term[1], term[2], term[3]] as const : term;
  const left = printTerm(a, indent + '  ');
  const right = printTerm(b, indent + '  ');
  const inline = `(${op} ${left} ${right})`;
  if (op === 'image' || indent.length + inline.length <= 35) return inline;
  return `(${op}\n${indent}  ${left}\n${indent}  ${right})`;
}

// Only element types vary. Each parameter starts with a fresh type variable.
// A set operation identifies its operands' types. The image fixes Token → Word.
type Element = 'Token' | 'Word' | { bound?: Element };
function resolve(type: Element): Element {
  return typeof type === 'object' && type.bound ? resolve(type.bound) : type;
}

function unify(left: Element, right: Element, line: number): Element {
  const a = resolve(left), b = resolve(right);
  if (a === b) return a;
  if (typeof a === 'object') {
    a.bound = b;
    return b;
  }
  if (typeof b === 'object') {
    b.bound = a;
    return a;
  }
  throw new Error(`Line ${line} needs two sets of the same type. Use w[…] to turn tokens into words.`);
}

type Scope<T> = Map<string, T>;
type Call = (name: string, a: Element, b: Element) => Element;

// The function body sees the readers and its own arguments, never a later
// definition. Rechecking with concrete arguments keeps each use independent.
function infer(term: Term, scope: Scope<Element>, line: number, call?: Call): Element {
  if (typeof term === 'string') {
    const type = scope.get(term);
    if (!type) throw new Error(`Line ${line} refers to “${term}”. Use A, B, a parameter or an earlier definition.`);
    return type;
  }
  const check = (t: Term) => infer(t, scope, line, call);
  if (term[0] === 'call') {
    if (!call) throw new Error(`Line ${line} cannot call “${term[1]}” here. Define a nonrecursive function first.`);
    return call(term[1], check(term[2]), check(term[3]));
  }
  if (term[0] === 'image') {
    const input = check(term[2]);
    if (resolve(input) === 'Word') throw new Error(`Line ${line} needs tokens inside w[…]. These are already words.`);
    unify(input, 'Token', line);
    return 'Word';
  }
  return unify(check(term[1]), check(term[2]), line);
}

function compileStudy(source: string) {
  const { name, minimum, fn, definitions } = parseStudy(source);
  const inputs: Scope<Element> = new Map([['A', 'Token'], ['B', 'Token']]);
  const types = new Map(inputs);
  const forms: string[] = [];
  let signature: string | undefined;
  if (fn) {
    const x: Element = {}, y: Element = {};
    const scope = new Map(inputs).set(fn.x, x).set(fn.y, y);
    const result = infer(fn.term, scope, fn.number);
    const variables = new Map<Element, string>();
    function show(type: Element) {
      const resolved = resolve(type);
      if (typeof resolved === 'string') return `Set<${resolved}>`;
      if (!variables.has(resolved)) variables.set(resolved, variables.size ? 'β' : 'α');
      return `Set<${variables.get(resolved)}>`;
    }
    signature = `${show(x)} × ${show(y)} → ${show(result)}`;
    forms.push(`  (define ${fn.name}\n    (lambda (${fn.x} ${fn.y})\n      ${printTerm(fn.term, '      ')}))`);
  }
  for (const { name, term, number, formula } of definitions) {
    const type = infer(term, types, number, (callee, x, y) => {
      if (!fn || fn.name !== callee) throw new Error(`Line ${number} calls unknown function “${callee}”.`);
      return infer(fn.term, new Map(inputs).set(fn.x, x).set(fn.y, y), number);
    });
    if (type !== 'Word') throw new Error(`Line ${number} needs a word result. Try w[${formula}].`);
    types.set(name, type);
    forms.push(`  (define ${name}\n    ${printTerm(term)})`);
  }
  const rsx = `(study ${name}\n  (mark (>= score ${minimum}))\n\n${forms.join('\n\n')})`;
  return { name, minimum, definitions, fn, signature, rsx };
}

type Members = Set<string>;
function run(program: ReturnType<typeof compileStudy>, base: Base) {
  const { name, minimum, definitions, fn, signature, rsx } = program;
  const rows = markReadings(base, minimum);
  const inputs: Scope<Members> = new Map([
    ['A', new Set(rows.filter(r => r.a).map(r => r.id))],
    ['B', new Set(rows.filter(r => r.b).map(r => r.id))],
  ]);
  const scope = new Map(inputs);

  function evaluate(term: Term, env: Scope<Members>): Members {
    if (typeof term === 'string') return env.get(term)!;
    if (term[0] === 'call') {
      if (!fn) throw new Error('Missing function.');
      const a = evaluate(term[2], env), b = evaluate(term[3], env);
      return evaluate(fn.term, new Map(inputs).set(fn.x, a).set(fn.y, b));
    }
    if (term[0] === 'image') {
      const tokens = evaluate(term[2], env);
      return new Set(rows.filter(r => tokens.has(r.id)).map(r => r.word));
    }
    const a = evaluate(term[1], env), b = evaluate(term[2], env);
    const { keep } = operations[term[0]];
    return new Set([...a, ...b].filter(x => keep(a.has(x), b.has(x))));
  }

  const results = definitions.map(({ name, formula, term }) => {
    // Keep the actual witnesses before the outer image collapses equal words.
    const project = typeof term !== 'string' && term[0] === 'image';
    const members = evaluate(project ? term[2] : term, scope);
    const selected = rows.filter(r => members.has(project ? r.id : r.word));
    const values = new Set(selected.map(r => r.word));
    const tokens = project ? selected.map(r => r.id) : undefined;
    scope.set(name, values);
    return { name, formula, term, values, tokens };
  });
  const [a, b] = results;
  const differences = [...new Set([...a.values, ...b.values])].filter(word => a.values.has(word) !== b.values.has(word));
  return { name, minimum, results, differences, rsx, signature, fn };
}

export function evaluateStudy(source: string, base: Base) {
  const program = compileStudy(source);
  const study = run(program, base);
  return { ...study, vary: (word: string) => varyPair(program, base, word) };
}

// Change only the marks of a repeated word. Keep a score if it already
// produces the requested mark, otherwise use the closest score with the new mark.
function varyPair(program: ReturnType<typeof compileStudy>, base: Base, word: string) {
  const pair = base.filter(row => row.word === word);
  if (pair.length !== 2) throw new Error('Choose a word with exactly two occurrences.');
  const [first, second] = pair;
  const choices = [[], [first], [second], pair];
  const label = (choice: Base) => choice.map(r => r.id).join(' + ') || 'None';
  const { minimum } = program;
  function score(value: Base[number]['first'], marked: boolean) {
    if ((value >= minimum) === marked) return value;
    return marked ? minimum : minimum === 2 ? 1 : 0;
  }
  return choices.flatMap(a => choices.map(b => {
    const variant: Base = base.map(row => row.word !== word ? row : {
      ...row, first: score(row.first, a.includes(row)), second: score(row.second, b.includes(row)),
    });
    const current = variant.every((row, i) => row.first === base[i].first && row.second === base[i].second);
    const { differences } = run(program, variant);
    return { a: label(a), b: label(b), base: variant, current, differences };
  }));
}
