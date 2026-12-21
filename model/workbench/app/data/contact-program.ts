import { contact } from './schema/contact';

// Shared with the CLI. Only the declaration is used here, never contact values.
const fields = contact.specification.features;
export const contactProgram = {
  gdsl: { name: 'form.program', attributes: { 'form.logic': 'MVC' } },
  sdsl: [{ name: 'MVC', version: '1' }],
  shape: {
    required_fields: fields.filter(f => f.required).map(f => f.id),
    optional_fields: fields.filter(f => !f.required).map(f => f.id),
    type_constraints: Object.fromEntries(fields.map(f => [f.id, 'string'])),
    validation_rules: Object.fromEntries(fields.map(f => [f.id, f.kind])),
  },
  applicationForms: [{
    name: contact.specification.models[0].label, domain: contact.specification.id,
    features: fields.map(f => f.id + (f.required ? '' : '?') + ': string'),
  }],
  morph: { patterns: ['algo.pagerank', 'form.return'] },
};
