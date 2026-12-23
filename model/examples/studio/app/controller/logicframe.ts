import type { Program } from '@sdk/sdsl/logicframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/logicframe';
import { LogicFrameView } from '@/view/logicframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/logicframe/actions';

export type LogicFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class LogicFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new LogicFrameView({ ...await load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return this.withApi(api => api.logicframe.collect(program));
  }
}
