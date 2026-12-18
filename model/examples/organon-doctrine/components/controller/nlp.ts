'use server';

import { Experiment, type Analysis } from '@data/schema/nlp';
import { saveRecord } from '@controller/record';
import { analyze } from '@model/nlp';
import type { RecordDraft } from '@graphics/form/record';

export async function runExperiment(form: FormData): Promise<{ draft: RecordDraft; analysis?: Analysis }> {
  let analysis: Analysis | undefined;
  let values: RecordDraft["values"] = {};
  const draft = await saveRecord(form, Experiment, async input => {
    try {
      analysis = await analyze(input);
      values = input;
      return { status: 'success', data: null, message: 'Evaluated' };
    } catch {
      return { status: 'error', data: null, message: 'The Kernel could not evaluate this study. Check the installed Doctrine design.' };
    }
  });
  return { draft: draft ?? { values }, analysis };
}
