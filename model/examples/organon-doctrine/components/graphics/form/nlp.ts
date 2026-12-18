import { Tokenizer, type Experiment } from '@data/schema/nlp';
import { FormShapeSchema } from '@graphics/schema/form';

export const sample: Experiment = {
  corpus: 'We study logic.\nWe study logic together.\nIs this logic?',
  token: 'logic', tokenizer: Tokenizer.options[0],
};

export const nlpForm = FormShapeSchema.parse({
  fields: [
    { id: 'corpus', label: 'Corpus · one document per line', type: 'textarea', required: true, maxLength: 4096 },
    { id: 'token', label: 'Exact token', type: 'text', required: true, maxLength: 80 },
    { id: 'tokenizer', label: 'Tokenizer', type: 'select', required: true,
      options: Tokenizer.options.map(value => ({ label: value, value })) },
  ],
  layout: {
    title: 'Experiment', columns: 'single',
    actions: [
      { id: 'cancel', type: 'button', label: 'Reset', variant: 'secondary' },
      { id: 'submit', type: 'submit', label: 'Analyze', variant: 'primary' },
    ],
  },
  state: { status: 'idle' },
});
