import { formCatalogSchema, savedCatalogSchema } from '@data/schema/form-catalog';
import { GraphWorkbench } from './graph-workbench';

export class FormCatalogModel extends GraphWorkbench {
  async saved() {
    const data = await this.call({ facade: 'form_eval', op: 'savedCatalog' });
    return savedCatalogSchema.parse(data).record;
  }

  async inspect() {
    const data = await this.call({ facade: 'form_eval', op: 'catalog' });
    return formCatalogSchema.parse(data);
  }
}
