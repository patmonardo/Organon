// The real arithmetic fragment used by the SML Designer. A string in a term
// names a bound variable. Applications refer to earlier unary definitions.
export type Term = string | bigint | readonly ['apply', string, Term] | readonly ['neg', Term] |
  readonly ['pow', Term, number] | readonly ['+' | '-' | '*' | '/', Term, Term];

export type Feature = { name: string; parameter: string; body: Term };
export type Predicate = readonly ['=' | '!=' | '<' | '<=' | '>' | '>=', Term, Term];
export type Model = {
  name: string;
  variable: string;
  features: readonly Feature[];
  assumptions: readonly Predicate[];
  claim: Predicate;
};

// Both plans produce unchecked HOL Light source. Only HOL Light can return a theorem.
export type Plan = 'goal' | 'REAL_FIELD';

function identifier(name: string) {
  if (typeof name !== 'string' || !/^[A-Za-z]\w*$/.test(name)) throw new Error('Invalid HOL identifier.');
  return 'v_' + name;
}

/** Close the claim over its real variable, retaining all hypotheses. */
export function goal(model: Model): string {
  const definitions = new Map<string, string>();
  const variable = identifier(model.variable);
  function term(t: Term, scope: string): string {
    if (typeof t === 'bigint') return t < 0n ? '(-- &' + -t + ')' : '&' + t;
    if (typeof t === 'string') {
      if (t !== scope) throw new Error('Unbound HOL variable ' + t);
      return identifier(t);
    }
    const [op, a, b] = t;
    switch (op) {
      case 'apply': {
        const lambda = definitions.get(a);
        if (!lambda) throw new Error('Unknown HOL feature ' + a);
        const result = '(' + lambda + ' ' + term(b, scope) + ')';
        if (result.length > 16000) throw new Error('The expanded HOL term is too large.');
        return result;
      }
      case 'neg': return '(-- ' + term(a, scope) + ')';
      case 'pow':
        if (!Number.isSafeInteger(b) || b < 0) throw new Error('Expected a natural exponent.');
        return '(' + term(a, scope) + ' pow ' + b + ')';
      case '+': case '-': case '*': case '/':
        return '(' + term(a, scope) + ' ' + op + ' ' + term(b, scope) + ')';
      default: throw new Error('Unknown HOL operation.');
    }
  }

  for (const { name, parameter, body } of model.features) {
    identifier(name);
    if (name === model.variable || definitions.has(name)) throw new Error('Duplicate HOL name ' + name);
    const lambda = '(\\' + identifier(parameter) + ':real. ' + term(body, parameter) + ')';
    definitions.set(name, lambda);
  }

  function predicate([op, left, right]: Predicate) {
    const a = term(left, model.variable);
    const b = term(right, model.variable);
    if (op === '!=') return '~(' + a + ' = ' + b + ')';
    if (!['=', '<', '<=', '>', '>='].includes(op)) throw new Error('Unknown HOL comparison.');
    return a + ' ' + op + ' ' + b;
  }
  return '!' + variable + ':real. ' + [...model.assumptions, model.claim].map(predicate).join(' ==> ');
}

export function light(model: Model, plan: Plan = 'goal'): string {
  const quoted = '`' + goal(model) + '`';
  switch (plan) {
    case 'goal': return 'g ' + quoted + ';;';
    case 'REAL_FIELD': return 'prove\n (' + quoted + ',\n  REPEAT GEN_TAC THEN BETA_TAC THEN CONV_TAC REAL_FIELD);;';
    default: throw new Error('Unknown HOL Light plan.');
  }
}
