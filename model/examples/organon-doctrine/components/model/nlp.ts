import { execFile } from 'node:child_process';
import { resolve } from 'node:path';
import { promisify } from 'node:util';
import { Analysis, documents, Experiment, Tokenizer } from '@data/schema/nlp';

const kernel = resolve(process.cwd(), '../../../target/debug/examples/dataset_doctrine');
const execute = promisify(execFile);

export async function analyze(input: Experiment): Promise<Analysis> {
  const proposal = Experiment.parse(input);
  const request = execute(kernel, ['analyze'], { timeout: 15000 });
  request.child.stdin?.end(JSON.stringify(proposal));
  const { stdout } = await request;
  const result = Analysis.parse(JSON.parse(stdout));
  const texts = documents(proposal.corpus);
  if (result.token !== proposal.token || result.tokenizer !== proposal.tokenizer ||
    result.documents.length !== texts.length || result.documents.some((doc, i) => doc.text !== texts[i]) ||
    result.specification.tokenizers.join() !== Tokenizer.options.join()) {
    throw Error('The installed study returned a different proposal.');
  }
  return result;
}
