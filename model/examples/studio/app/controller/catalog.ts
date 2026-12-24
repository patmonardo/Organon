import type { PluginRequest } from '@sdk/sdsl/idea';
import { methodCatalog } from '@/data/pinakes/methods';
import { load } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';

export class CatalogController {
  static async display(request: PluginRequest) {
    const { view: mode, group } = request.query;
    const form = mode === 'form' || mode === 'saved' || group === 'components' || group === 'resources';
    const view = new CatalogView(form ? await load(request) : methodCatalog());
    return view.display();
  }
}
