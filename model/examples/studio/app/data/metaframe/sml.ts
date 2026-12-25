import { add, at, constant, divide, multiply, power, substitute, variable, zero, type Polynomial } from './polynomial';

export const examples = {
  pairs: {
    title: 'New pairs',
    question: 'Add one member to a collection of n. How many new unordered pairs can you form?',
    try: 'Replace n + 1 with n + 2. Can you repair the right side of the claim?',
    source: `schema NewPairs
  n : real
  pairs : real → real := λx. x * (x - 1) / 2
where
  n ≥ 0
claim
  pairs(n + 1) - pairs(n) = n`,
  },
  squares: {
    title: 'Odd numbers',
    question: 'Grow a square by one row and one column. How many new cells appear?',
    try: 'Try the derivative of square. Why does a whole step add one more cell?',
    source: `schema GrowingSquare
  n : real
  square : real → real := λx. x^2
where
  n ≥ 0
claim
  square(n + 1) - square(n) = 2*n + 1`,
  },
  cubes: {
    title: 'Sum of cubes',
    question: 'Is the next cube the change in the square of a triangular number?',
    try: 'Take a forward difference of total and compare it with the expansion of the right side.',
    source: `schema SumOfCubes
  n : real
  triangle : real → real := λx. x*(x + 1)/2
  total : real → real := λx. triangle(x)^2
where
  n ≥ 0
claim
  total(n + 1) - total(n) = (n + 1)^3`,
  },
  falseClaim: {
    title: 'A counterexample',
    question: 'Two formulas agree at zero and one. Must they agree everywhere?',
    try: 'Inspect the first disagreement, then try changing the exponent to 1.',
    source: `schema Agreement
  t : real
  square : real → real := λx. x^2
where
  t ≥ 0
claim
  square(t) = t`,
  },
};

// Keep applications and grouping intact even when the polynomial simplifies.
export type Term = string | bigint | ['apply', string, Term] | ['neg', Term] |
  ['pow', Term, number] | [keyof typeof operators, Term, Term];
type Expression = { poly: Polynomial; tree: Term; hol: string };
type Definition = Expression & { name: string; parameter: string; body: string };
const definition = /^([A-Za-z]\w*)\s*:\s*real\s*→\s*real\s*:=\s*λ\s*([A-Za-z]\w*)\s*\.\s*(.+)$/;
const reserved = new Set(['schema', 'claim', 'where', 'real', 'lambda', 'define', 'given', 'assume', 'add', 'sub', 'mul', 'div', 'neg', 'pow']);
const holName = (name: string) => 'v_' + name;
const operators = { '+': 'add', '-': 'sub', '*': 'mul', '/': 'div' } as const;

export function rsxTerm(t: Term): string {
  if (!Array.isArray(t)) return String(t);
  if (t[0] === 'apply') return '(' + t[1] + ' ' + rsxTerm(t[2]) + ')';
  if (t[0] === 'neg') return '(neg ' + rsxTerm(t[1]) + ')';
  if (t[0] === 'pow') return '(pow ' + rsxTerm(t[1]) + ' ' + t[2] + ')';
  return '(' + operators[t[0]] + ' ' + rsxTerm(t[1]) + ' ' + rsxTerm(t[2]) + ')';
}

function expression(text: string, name: string, functions: Definition[]): Expression {
  const tokens = text.match(/[A-Za-z][A-Za-z0-9_]*|[0-9]+|[^\s]/gu) ?? [];
  if (tokens.length > 120) throw new Error('Use at most 120 tokens in one expression.');
  let pos = 0;
  function accept(s: string) {
    if (tokens[pos] !== s) return false;
    pos++;
    return true;
  }
  function close() {
    if (!accept(')')) throw new Error('Expected a closing parenthesis.');
  }
  function atom(): Expression {
    if (accept('(')) {
      const inner = sum();
      close();
      return inner;
    }
    const t = tokens[pos++];
    if (!t) throw new Error('Expected a number, variable or function.');
    if (/^\d+$/.test(t)) {
      if (t.length > 32) throw new Error('Use at most 32 digits per integer.');
      const n = BigInt(t);
      return { poly: constant(n), tree: n, hol: '&' + n };
    }
    if (t === name) return { poly: variable, tree: name, hol: holName(name) };
    const fn = functions.find(f => f.name === t);
    if (!fn) throw new Error('Unknown symbol “' + t + '”. The variable here is ' + name + '.');
    const parens = accept('(');
    const arg = parens ? sum() : atom();
    if (parens) close();
    const hol = '((\\' + holName(fn.parameter) + ':real. ' + fn.hol + ') ' + arg.hol + ')';
    if (hol.length > 16000) throw new Error('The expanded HOL term is too large.');
    return { poly: substitute(fn.poly, arg.poly), hol, tree: ['apply', t, arg.tree] };
  }
  function factor(): Expression {
    if (accept('-')) {
      const v = factor();
      return { poly: multiply(constant(-1n), v.poly), tree: ['neg', v.tree], hol: '(-- ' + v.hol + ')' };
    }
    const v = atom();
    if (!accept('^')) return v;
    const exponent = tokens[pos++];
    if (!/^\d+$/.test(exponent ?? '') || Number(exponent) > 24) throw new Error('Use an integer exponent from 0 to 24.');
    const n = Number(exponent);
    return { poly: power(v.poly, n), tree: ['pow', v.tree, n], hol: '(' + v.hol + ' pow ' + n + ')' };
  }
  function combine(a: Expression, op: keyof typeof operators, b: Expression): Expression {
    const poly = op === '*' ? multiply(a.poly, b.poly) : op === '/' ? divide(a.poly, b.poly)
      : add(a.poly, b.poly, op === '-' ? -1n : 1n);
    return { poly, tree: [op, a.tree, b.tree], hol: '(' + a.hol + ' ' + op + ' ' + b.hol + ')' };
  }
  function product() {
    let v = factor();
    while (tokens[pos] === '*' || tokens[pos] === '/') v = combine(v, tokens[pos++] as '*' | '/', factor());
    return v;
  }
  function sum() {
    let v = product();
    while (tokens[pos] === '+' || tokens[pos] === '-') v = combine(v, tokens[pos++] as '+' | '-', product());
    return v;
  }
  const result = sum();
  if (pos !== tokens.length) throw new Error('Unexpected “' + tokens[pos] + '”. Write multiplication with *.');
  return result;
}

function normalize(s: string) {
  return s.trim().replaceAll('ℝ', 'real').replaceAll('·', '*').replaceAll('->', '→').replaceAll('>=', '≥').replaceAll('<=', '≤')
    .replaceAll('\\', 'λ').replaceAll('−', '-').replaceAll('×', '*').replaceAll('²', '^2').replaceAll('³', '^3');
}

export function readFormula(d: Design, formula: string) {
  if (formula.length > 500) throw new Error('Use at most 500 characters.');
  return expression(normalize(formula), d.name, d.functions);
}

export function calculate(d: Design, formula: string) {
  return readFormula(d, formula).poly;
}

// The schema has one real variable. Definitions are closed over their own
// parameter and earlier functions. Only the final equality is a conjecture.
export function readSchema(source: string) {
  if (source.length > 3000) throw new Error('Use at most 3000 characters.');
  const lines = source.split('\n').map((s, i) => ({ line: i + 1, text: normalize(s) })).filter(row => row.text);
  let i = 0;
  function take(pattern: RegExp, message: string) {
    const match = lines[i++]?.text.match(pattern);
    if (!match) throw new Error(message);
    return match;
  }
  try {
    const [, schema] = take(/^schema\s+([A-Za-z]\w*)$/, 'Start with schema and a name.');
    const [, name] = take(/^([A-Za-z]\w*)\s*:\s*real$/, 'Declare one real variable, for example n : real.');
    if (reserved.has(name)) throw new Error('Choose a different variable name.');
    const functions: Definition[] = [];
    while (lines[i] && lines[i].text !== 'where' && lines[i].text !== 'claim') {
      const [, f, parameter, body] = take(definition, 'Expected f : real → real := λx. x^2 or a where or claim line.');
      if (reserved.has(f) || reserved.has(parameter) || f === name || f === parameter ||
        functions.some(d => d.name === f || d.name === parameter)) throw new Error('Function and parameter names must be unambiguous.');
      if (functions.length >= 6) throw new Error('Use at most six definitions.');
      functions.push({ name: f, parameter, body, ...expression(body, parameter, functions) });
    }
    let lower = -6, upper = 12;
    const assumptions: string[] = [];
    const predicates: string[] = [];
    const conditions: string[] = [];
    if (lines[i]?.text === 'where') {
      i++;
      do {
        const [, v, op, literal] = take(/^([A-Za-z]\w*)\s*(≥|≤|<|>)\s*(-?\d{1,4})$/, 'Use a bound such as ' + name + ' ≥ 0.');
        if (v !== name) throw new Error('The bound must use ' + name + '.');
        const n = Number(literal);
        const symbol = op === '≥' ? '>=' : op === '≤' ? '<=' : op;
        assumptions.push(v + ' ' + op + ' ' + n);
        predicates.push(holName(v) + ' ' + symbol + ' ' + (n < 0 ? '(-- &' + -n + ')' : '&' + n));
        conditions.push('(' + symbol + ' ' + v + ' ' + n + ')');
        if (op === '≥' || op === '>') lower = Math.max(lower, n + Number(op === '>'));
        else upper = Math.min(upper, n - Number(op === '<'));
      } while (lines[i] && lines[i].text !== 'claim');
    }
    take(/^claim$/, 'Put claim on its own line.');
    const [, lhs, rhs] = take(/^([^=]+)=([^=]+)$/, 'Write one equality after claim.');
    const left = expression(lhs.trim(), name, functions);
    const right = expression(rhs.trim(), name, functions);
    if (lines[i]) { i++; throw new Error('Only one claim is allowed.'); }
    const residual = add(left.poly, right.poly, -1n);
    const identical = zero(residual);
    const samples = Array.from({ length: Math.max(0, upper - lower + 1) }, (_, k) => {
      const x = lower + k;
      return { x, left: at(left.poly, x).text, right: at(right.poly, x).text, matches: at(residual, x).value === 0n };
    });
    const counterexample = samples.find(row => !row.matches);
    const rsx = ['(schema ' + schema, '  (given ' + name + ' real)',
      ...functions.map(f => '  (define ' + f.name + ' (lambda (' + f.parameter + ':real) ' + rsxTerm(f.tree) + '))'),
      ...conditions.map(s => '  (assume ' + s + ')'), '  (claim (= ' + rsxTerm(left.tree) + ' ' + rsxTerm(right.tree) + ')))'].join('\n');
    const goal = '!' + holName(name) + ':real. ' + [...predicates, left.hol + ' = ' + right.hol].join(' ==> ');
    const hol = identical ? 'prove\n (`' + goal + '`,\n  REPEAT STRIP_TAC THEN BETA_TAC THEN CONV_TAC REAL_FIELD);;'
      : 'g `' + goal + '`;;';
    return { schema, name, functions, assumptions, claim: lines[i - 1].text, left, right, residual,
      identical, samples, counterexample, rsx, hol };
  } catch (e) {
    throw new Error('Line ' + (lines[Math.max(0, i - 1)]?.line ?? source.split('\n').length) + ' · ' + (e as Error).message);
  }
}

export type Design = ReturnType<typeof readSchema>;

export function inspectSchema(source: string) {
  try { return { design: readSchema(source) }; }
  catch (e) { return { error: (e as Error).message }; }
}

export function sampleAt(design: Design, input: number) {
  return design.samples.find(s => s.x === input) ?? design.samples.at(0);
}
