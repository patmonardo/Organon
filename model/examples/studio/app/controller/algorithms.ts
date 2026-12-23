import type { StudioApi } from '../api.generated';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/algorithms';
import { AlgorithmsView } from '@/view/algorithms';
import { StudioController } from './studio';
import { pageRank, degreeCentrality, wcc } from '@/(controller)/algorithms/actions';

export type AlgorithmsModel = Awaited<ReturnType<typeof load>> & {
  pageRank: typeof pageRank;
  degreeCentrality: typeof degreeCentrality;
  wcc: typeof wcc;
};

export class AlgorithmsController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new AlgorithmsView({ ...await load(request), pageRank, degreeCentrality, wcc });
    return view.display();
  }

  static pageRank(input: Parameters<StudioApi['algorithms']['pageRank']>[0]) {
    return this.withApi(api => api.algorithms.pageRank(input));
  }

  static degreeCentrality(input: Parameters<StudioApi['algorithms']['degreeCentrality']>[0]) {
    return this.withApi(api => api.algorithms.degreeCentrality(input));
  }

  static wcc(input: Parameters<StudioApi['algorithms']['wcc']>[0]) {
    return this.withApi(api => api.algorithms.wcc(input));
  }
}
