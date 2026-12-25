// Pure SML, Q[x]. Coefficients are in ascending order over one positive
// denominator. No floating point or sampling enters an identity check.
export type Polynomial = { readonly coeff: readonly bigint[]; readonly den: bigint };

const abs = (n: bigint) => n < 0n ? -n : n;
function gcd(a: bigint, b: bigint) {
  while (b) [a, b] = [b, a % b];
  return abs(a);
}

function normal(coeff: bigint[], den = 1n): Polynomial {
  if (!den) throw new Error('Division by zero.');
  while (coeff.length > 1 && !coeff.at(-1)) coeff.pop();
  if (coeff.length > 25) throw new Error('This desk supports polynomials through degree 24.');
  const factor = coeff.reduce(gcd, abs(den)) * (den < 0n ? -1n : 1n);
  const result = { coeff: coeff.map(c => c / factor), den: den / factor };
  if ([...result.coeff, result.den].some(x => abs(x) >= 2n ** 512n)) {
    throw new Error('The coefficients are too large. Try a smaller expression.');
  }
  return result;
}

export const constant = (n: bigint) => normal([n]);
export const variable = normal([0n, 1n]);
export const zero = (p: Polynomial) => p.coeff.length === 1 && p.coeff[0] === 0n;

export function add(a: Polynomial, b: Polynomial, sign = 1n) {
  return normal(Array.from({ length: Math.max(a.coeff.length, b.coeff.length) }, (_, i) =>
    (a.coeff[i] ?? 0n) * b.den + sign * (b.coeff[i] ?? 0n) * a.den), a.den * b.den);
}

export function multiply(a: Polynomial, b: Polynomial) {
  const coeff = Array<bigint>(a.coeff.length + b.coeff.length - 1).fill(0n);
  a.coeff.forEach((x, i) => b.coeff.forEach((y, j) => { coeff[i + j] += x * y; }));
  return normal(coeff, a.den * b.den);
}

export function divide(a: Polynomial, b: Polynomial) {
  if (b.coeff.length !== 1) throw new Error('The divisor must simplify to a nonzero constant.');
  return normal(a.coeff.map(c => c * b.den), a.den * b.coeff[0]);
}

export function power(p: Polynomial, n: number) {
  let result = constant(1n);
  for (let i = 0; i < n; i++) result = multiply(result, p);
  return result;
}

export function substitute(p: Polynomial, x: Polynomial) {
  const result = p.coeff.reduceRight((sum, c) => add(multiply(sum, x), constant(c)), constant(0n));
  return divide(result, constant(p.den));
}

export function derivative(p: Polynomial) {
  return p.coeff.length === 1 ? constant(0n) : normal(p.coeff.slice(1).map((v, i) => v * BigInt(i + 1)), p.den);
}

export function difference(p: Polynomial) {
  return add(substitute(p, add(variable, constant(1n))), p, -1n);
}

// Evaluation at an integer has no degree growth. Keep the exact result even
// if it exceeds the symbolic coefficient limit.
export function at(p: Polynomial, x: number) {
  const value = p.coeff.reduceRight((sum, c) => sum * BigInt(x) + c, 0n);
  const factor = gcd(value, p.den);
  const numerator = value / factor, denominator = p.den / factor;
  return { value, text: String(numerator) + (denominator === 1n ? '' : '/' + denominator) };
}

export function format(p: Polynomial, name: string) {
  const terms: string[] = [];
  for (let i = p.coeff.length - 1; i >= 0; i--) {
    const c = p.coeff[i];
    if (!c) continue;
    const factor = gcd(c, p.den);
    const n = abs(c / factor), d = p.den / factor;
    const sign = terms.length ? (c < 0 ? ' − ' : ' + ') : (c < 0 ? '−' : '');
    const degree = i < 2 ? '' : String(i).replace(/\d/g, digit => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(digit)]);
    const coeff = n === 1n && d === 1n && i ? '' : String(n) + (d === 1n ? '' : '/' + d);
    const prefix = i && d !== 1n ? '(' + coeff + ')·' : coeff;
    terms.push(sign + prefix + (i ? name + degree : ''));
  }
  return terms.join('') || '0';
}
