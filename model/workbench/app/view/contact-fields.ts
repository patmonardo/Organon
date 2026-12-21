import { contact } from '@data/schema/contact';
import { recordField } from '@graphics/schema/form';

// The edit form and the read-only trace use the same React controls.
export const contactFields = contact.shape.fields.map(recordField);
