import type { Program } from '@sdk/sdsl/graphframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/graphframe';
import { GraphFrameView } from '@/view/graphframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/graphframe/actions';

export type GraphFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class GraphFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new GraphFrameView({ ...await load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return this.withApi(api => api.graphframe.collect(program));
  }
}
