import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { applicationScope, connectApplicationServer } from './application-rest';

export class FormCatalogModel {
  private readonly scope = applicationScope();
  private readonly form;

  constructor(port = connectApplicationServer()) {
    this.form = createAgentApi(port).form;
  }

  async saved() {
    const result = await this.form.savedCatalog(this.scope);
    if (!result.ok) throw result.error;
    return result.output;
  }

  async inspect() {
    const result = await this.form.catalog(this.scope);
    if (!result.ok) throw result.error;
    return result.output;
  }
}
