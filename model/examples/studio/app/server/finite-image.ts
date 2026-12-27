import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

export const hol = readFileSync(resolve(process.cwd(), '../../../gds/examples/dataset_bf_identity.ml'), 'utf8');
