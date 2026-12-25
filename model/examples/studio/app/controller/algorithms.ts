import type { StudioApi } from '../api.generated';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { AlgorithmsModel } from '@/model/algorithms';
import { AlgorithmsView } from '@/view/algorithms';
import { withApi } from '@/server/with-api';
import { pageRank, degreeCentrality, wcc } from '@/(controller)/algorithms/actions';

export class AlgorithmsController {
  static display(request: PluginRequest) {
    const view = new AlgorithmsView({ ...AlgorithmsModel.load(request), pageRank, degreeCentrality, wcc });
    return view.display();
  }

  static pageRank(input: Parameters<StudioApi['algorithms']['pageRank']>[0]) {
    return withApi(api => api.algorithms.pageRank(input));
  }

  static degreeCentrality(input: Parameters<StudioApi['algorithms']['degreeCentrality']>[0]) {
    return withApi(api => api.algorithms.degreeCentrality(input));
  }

  static wcc(input: Parameters<StudioApi['algorithms']['wcc']>[0]) {
    return withApi(api => api.algorithms.wcc(input));
  }
}
