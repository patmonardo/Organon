import { contact } from '@data/schema/contact';
import { FormFieldSchema } from '@graphics/schema/form';

// The edit form and the read-only trace use the same React controls.
export const contactFields = contact.shape.fields.map(field => FormFieldSchema.parse({
  ...field,
  label: field.required ? field.label : `${field.label} (optional)`,
  maxLength: field.validation?.maxLength,
}));
