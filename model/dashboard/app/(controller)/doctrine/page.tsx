import { doctrineCollection } from '@model/doctrine-catalog';
import { DoctrineWorkbench } from '@view/doctrine-workbench';

export const metadata = { title: 'Doctrine Workbench · Organon Dashboard' };

export default function Doctrine() {
  return <DoctrineWorkbench collection={doctrineCollection()} />;
}
