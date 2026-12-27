import { formatScript } from '@sdk/sdsl/metaframe';
import { initialScript } from '@sdk/sdsl/metaframe/script';
import { initialDesign, markTokens, readings } from './sets';
import { coverageProgram, initial } from './supplier-coverage';

// Use the same typed builders as the studies. These are their opening proposals.
export const examples = {
  terms: { title: 'Terms', script: () => initialScript },
  readings: { title: 'Reader agreement', script: () =>
    formatScript(markTokens(readings, initialDesign.minimum, initialDesign.plan)) },
  offers: { title: 'Supplier coverage', script: () =>
    formatScript(coverageProgram('supplier', new Set(initial))) },
};
export type Example = keyof typeof examples;
