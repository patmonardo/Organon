import { provider, SortSchema } from '@data/schema/doctrine';
import { FormShapeSchema, type FormShape } from '@graphics/schema/form';
import { Form } from './form';

export class DoctrineForm extends Form<FormShape> {
  protected async createForm() {
    return FormShapeSchema.parse({
      fields: [{
        id: 'provides', label: 'Sort provided by ' + provider, type: 'select',
        required: true, defaultValue: SortSchema.options[0],
        options: SortSchema.options.map(value => ({ label: value, value })),
      }],
      layout: {
        title: 'Feature declaration', columns: 'single',
        actions: [
          { id: 'cancel', type: 'button', label: 'Reset', variant: 'secondary' },
          { id: 'submit', type: 'submit', label: 'Review', variant: 'primary' },
        ],
      },
      state: this.state,
    });
  }

  protected editForm() { return this.createForm(); }
}
