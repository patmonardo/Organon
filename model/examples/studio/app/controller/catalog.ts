import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';

export class CatalogController {
  static async display(request: PluginRequest) {
    const view = new CatalogView(await load(request));
    return view.display();
  }
}
