import { studioSection } from '@/data/pinakes/studio-links';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { CatalogModel } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';

export class CatalogController {
  static async display(request: PluginRequest) {
    const { view: mode, group } = request.query;
    if (studioSection(mode, request.query.section)) {
      return new CatalogView(await CatalogModel.studio(request.host)).display();
    }
    const form = mode === 'form' || mode === 'saved' || group === 'components' || group === 'resources';
    const view = new CatalogView(form ? await CatalogModel.load(request) : CatalogModel.methods());
    return view.display();
  }
}
