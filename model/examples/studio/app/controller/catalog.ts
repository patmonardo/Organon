import { studioSection } from '@/data/pinakes/studio-links';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { studioCatalog } from '@/model/studio-catalog';
import { localHost } from '@/model/monitor';
import { workspace } from '@/model/source';
import { methodCatalog } from '@/data/pinakes/methods';
import { load } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';

export class CatalogController {
  static async display(request: PluginRequest) {
    const { view: mode, group } = request.query;
    if (studioSection(mode, request.query.section)) {
      const repo = localHost(request.host) ? await workspace().catch(() => null) : null;
      return new CatalogView(await studioCatalog(repo)).display();
    }
    const form = mode === 'form' || mode === 'saved' || group === 'components' || group === 'resources';
    const view = new CatalogView(form ? await load(request) : methodCatalog());
    return view.display();
  }
}
