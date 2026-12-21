import { createElement } from 'react';
import { workbench } from '@model/workbench';
import { WorkbenchView } from '@view/workbench';

export const metadata = { title: 'Workbench · Organon Dashboard' };

export default function Workbench() {
  return createElement(WorkbenchView, { model: workbench });
}
