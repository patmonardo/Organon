import type { PluginRequest } from '@sdk/sdsl/idea';
import { widgetCatalog } from '@/model/widgets';
import { localHost } from '@/model/monitor';
import { workspace } from '@/model/source';
import { methodCatalog } from '@/data/pinakes/methods';
import { load } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';

export class CatalogController {
  static async display(request: PluginRequest) {
    const { view: mode, group } = request.query;
    if (mode === 'widgets') {
      const repo = localHost(request.host) ? await workspace().catch(() => null) : null;
      return new CatalogView(await widgetCatalog(repo)).display();
    }
    const form = mode === 'form' || mode === 'saved' || group === 'components' || group === 'resources';
    const view = new CatalogView(form ? await load(request) : methodCatalog());
    return view.display();
  }
}
