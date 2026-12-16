import { recordAgent } from '@organon/model/sdsl/record-context';
import { contact } from '@data/schema/contact';

// Read-only. The only input is a declaration ID, never a row ID or an action.
export function contactTrace(fieldId = 'sdsl.FeatureSpec:contact.email') {
  return recordAgent(contact.specification).trace(fieldId);
}

export type ContactTrace = NonNullable<ReturnType<typeof contactTrace>>;
