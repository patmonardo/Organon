import { workbench } from '@model/workbench';
import { WorkbenchView } from '@view/workbench';

export const metadata = { title: 'Workbench · Organon Dashboard' };

export default function Workbench() {
  return <WorkbenchView model={workbench} />;
}
