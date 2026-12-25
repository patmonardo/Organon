import { add, constant, derivative, divide, format, multiply, power, variable, type Polynomial } from './polynomial';
import { readFormula, readSchema, rsxTerm, type Design, type Term } from './sml';

export const transformations = {
  ratsimp: 'Simplify a rational expression by combining terms over a common denominator.',
  expand: 'Multiply out products and powers to see each term.',
  factor: 'Look for a product of simpler polynomials over the rationals.',
  diff: 'Differentiate with respect to the schema variable.',
};
export type Operation = keyof typeof transformations;

// A single real variable and closed unary functions. Inline applications and
// bind the free variable to n. No schema identifiers enter the Maxima program.
function lower(d: Design, tree: Term) {
  let remaining = 512;
  type Fragment = { text: string; precedence: number };
  const wrap = (x: Fragment, min: number) => x.precedence < min ? '(' + x.text + ')' : x.text;
  function visit(t: Term, x: Fragment): Fragment {
    if (--remaining < 0) throw new Error('Too many operations for one Maxima request.');
    if (typeof t === 'string') return x;
    if (typeof t === 'bigint') return { text: String(t), precedence: 5 };
    const [op, a, b] = t;
    if (op === 'apply') {
      const f = d.functions.find(fn => fn.name === a)!;
      return visit(f.tree, visit(b, x));
    }
    const left = visit(a, x);
    const precedence = op === 'pow' ? 4 : op === 'neg' ? 3 : op === '*' || op === '/' ? 2 : 1;
    const text = op === 'neg' ? '-' + wrap(left, 4) : op === 'pow' ? wrap(left, 5) + '^' + b
      : wrap(left, precedence) + ' ' + op + ' ' + wrap(visit(b, x), precedence + 1);
    if (text.length > 4096) throw new Error('The inlined expression is too large for Maxima.');
    return { text, precedence };
  }
  return visit(tree, { text: 'n', precedence: 5 }).text;
}

export function prepareMaxima(source: string, formula: string, op: Operation) {
  if (typeof source !== 'string' || typeof formula !== 'string' ||
      typeof op !== 'string' || !Object.hasOwn(transformations, op)) throw new Error('Invalid Maxima request.');
  const d = readSchema(source);
  const { tree, poly } = readFormula(d, formula);
  const command = op + '(' + lower(d, tree) + (op === 'diff' ? ',n' : '') + ')';
  return { command, name: d.name, input: rsxTerm(tree), expected: op === 'diff' ? derivative(poly) : poly };
}

// Decode the small polynomial subset of Maxima's Lisp representation.
// Headers carry simplification flags. Only the operator determines the arithmetic.
export function fromMaxima(text: string, name: string) {
  const tokens = text.match(/\(|\)|[^\s()]+/g) ?? [];
  const invalid = () => new Error('Maxima returned a tree outside the supported polynomial language.');
  if (tokens.length > 4096) throw invalid();
  let i = 0;
  function read(depth: number): { tree: Term; poly: Polynomial } {
    if (depth > 64) throw invalid();
    const t = tokens[i++];
    if (t === '$N') return { tree: name, poly: variable };
    if (/^-?\d{1,155}$/.test(t)) return { tree: BigInt(t), poly: constant(BigInt(t)) };
    if (t !== '(' || tokens[i++] !== '(') throw invalid();
    const op = tokens[i++];
    while (/^[A-Z]+$/.test(tokens[i] ?? '')) i++;
    if (tokens[i++] !== ')') throw invalid();
    let result = read(depth + 1);
    if (op === 'MEXPT') {
      const exponent = tokens[i++];
      if (!/^\d{1,2}$/.test(exponent) || Number(exponent) > 24) throw invalid();
      result = { tree: ['pow', result.tree, Number(exponent)], poly: power(result.poly, Number(exponent)) };
    } else if (op === 'RAT') {
      const den = read(depth + 1);
      if (typeof result.tree !== 'bigint' || typeof den.tree !== 'bigint' || den.tree <= 0n) throw invalid();
      result = { tree: ['/', result.tree, den.tree], poly: divide(result.poly, den.poly) };
    } else if (op === 'MPLUS' || op === 'MTIMES') {
      do {
        const next = read(depth + 1);
        result = op === 'MPLUS'
          ? { tree: ['+', result.tree, next.tree], poly: add(result.poly, next.poly) }
          : { tree: ['*', result.tree, next.tree], poly: multiply(result.poly, next.poly) };
      } while (tokens[i] !== ')');
    } else throw invalid();
    if (tokens[i++] !== ')') throw invalid();
    return result;
  }
  const result = read(0);
  if (i !== tokens.length) throw invalid();
  return result;
}

export function checkMaxima(request: ReturnType<typeof prepareMaxima>, tree: string) {
  const { name, expected } = request;
  const result = fromMaxima(tree, name);
  const matches = result.poly.den === expected.den && result.poly.coeff.length === expected.coeff.length &&
    result.poly.coeff.every((c, i) => c === expected.coeff[i]);
  return { matches, reading: rsxTerm(result.tree), normalized: format(result.poly, name), expected: format(expected, name) };
}
