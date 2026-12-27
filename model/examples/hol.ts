// Run from the repository root with corepack pnpm exec tsx model/examples/hol.ts.
// Paste the output into HOL Light. The TypeScript program only emits commands.
import * as HOL from '../src/sdsl/hol';

const inverse: HOL.Model = {
  name: 'Reciprocal',
  variable: 'x',
  features: [{ name: 'reciprocal', parameter: 'y', body: ['/', 1n, 'y'] }],
  assumptions: [['!=', 'x', 0n]],
  claim: ['=', ['*', ['apply', 'reciprocal', 'x'], 'x'], 1n],
};

// Multiplication cancels the reciprocal under the nonzero hypothesis.
console.log(HOL.light(inverse, 'REAL_FIELD'));

// Remove the hypothesis. The same claim now has a counterexample at zero.
console.log(HOL.light({ ...inverse, assumptions: [] }));
