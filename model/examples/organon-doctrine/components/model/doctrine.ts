import { execFile } from 'node:child_process';
import { resolve } from 'node:path';
import { promisify } from 'node:util';
import { ProposalSchema, ReviewSchema, ReceiptSchema, provider, type Proposal } from '@data/schema/doctrine';

const kernel = resolve(process.cwd(), '../../../target/debug/examples/dataset_doctrine');
const execute = promisify(execFile);

export async function evaluate(operation: 'review' | 'fit', input: Proposal) {
  const { provides } = ProposalSchema.parse(input);
  const { stdout } = await execute(kernel, [operation, provides], { timeout: 15000 });
  const response = JSON.parse(stdout);
  const result = ReviewSchema.parse(response);
  if (!result.model.features.some(f => f.name === provider && f.provides === provides)) {
    throw new Error('Kernel returned a different proposal');
  }
  return { ...result, receipt: operation === 'fit' ? ReceiptSchema.parse(response.receipt) : undefined };
}
