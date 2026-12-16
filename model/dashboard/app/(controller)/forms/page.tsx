import { doctrineReading } from '@model/doctrine';
import { contactReferrals, exampleForm, formSources } from '@model/forms';
import { FormsView } from '@view/forms';

export const metadata = { title: 'Form Manager · Organon Dashboard' };

export default function Forms() {
  return <FormsView example={exampleForm} study={contactReferrals} sources={formSources} reading={doctrineReading('forms')} />;
}
