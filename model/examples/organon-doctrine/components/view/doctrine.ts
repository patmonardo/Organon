import type { Proposal } from '@data/schema/doctrine';
import type { FormShape } from '@graphics/schema/form';
import { DoctrineForm } from '@graphics/form/doctrine';
import { FormView } from './form';

export class DoctrineView extends FormView<FormShape> {
  constructor(proposal: Proposal) {
    super(new DoctrineForm(proposal));
  }
}
