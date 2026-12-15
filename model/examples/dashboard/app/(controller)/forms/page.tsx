import { doctrineReading } from '@model/doctrine';
import { exampleForm } from '@model/forms';
import { FormsView } from '@view/forms';

export const metadata = { title: 'Forms · Organon Dashboard' };

export default function Forms() {
  return <FormsView example={exampleForm} reading={doctrineReading('forms')} />;
}
