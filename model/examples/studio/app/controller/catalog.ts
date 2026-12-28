import { collect } from '@/(controller)/baseframe/actions';
import { LogicController } from './logic';
import { studioSection } from '@/data/directory/studio-links';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { CatalogModel } from '@/model/catalog';
import { CatalogView } from '@/view/catalog';
import { grammarProgram } from '@/data/directory/grammar';
import { withApi } from '@/server/with-api';

export class CatalogController {
  static async logic(request: PluginRequest) {
    return LogicController.display(request);
  }

  static grammar({ query }: PluginRequest) {
    const initial = typeof query.name === 'string' ? query.name.slice(0, 96) : 'catalog.grammar';
    return new CatalogView({ ...CatalogModel.grammar(), initial }).display();
  }

  static checkName(text: string) {
    if (typeof text !== 'string' || !text.length || text.length > 96) throw new Error('Expected a short Directory name.');
    const program = grammarProgram(CatalogModel.grammar().lexicon, text);
    return withApi(api => api.logicframe.parse(program));
  }

  static async display(request: PluginRequest) {
    const { view: mode } = request.query;
    if (mode === 'gql') return new CatalogView({ ...await CatalogModel.directory(request), collect }).display();
    if (mode === 'dataset') return new CatalogView(await CatalogModel.dataset(request.host)).display();
    if (studioSection(mode, request.query.section)) {
      return new CatalogView(await CatalogModel.studio(request.host)).display();
    }
    return new CatalogView(await CatalogModel.workspace(request)).display();
  }
}
