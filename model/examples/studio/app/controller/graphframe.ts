import type { Program } from '@sdk/sdsl/graphframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { GraphFrameModel } from '@/model/graphframe';
import { GraphFrameView } from '@/view/graphframe';
import { withApi } from '@/server/with-api';
import { collect } from '@/(controller)/graphframe/actions';

export class GraphFrameController {
  static display(_request: PluginRequest) {
    const view = new GraphFrameView({ ...GraphFrameModel.load(), collect });
    return view.display();
  }

  static collect(program: Program) {
    return withApi(api => api.graphframe.collect(program));
  }
}
