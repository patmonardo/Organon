import type { Program } from '@sdk/sdsl/logicframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { LogicFrameModel } from '@/model/logicframe';
import { LogicFrameView } from '@/view/logicframe';
import { withApi } from '@/server/with-api';
import { collect, askSupplier, tokenize } from '@/(controller)/logicframe/actions';

export class LogicFrameController {
  static display(request: PluginRequest) {
    const view = new LogicFrameView({ ...LogicFrameModel.load(request), collect, askSupplier, tokenize });
    return view.display();
  }

  static tokenize(text: string, activityId?: string) {
    return withApi(api => api.logicframe.tokenize({ text }), activityId);
  }

  static askSupplier(question: string, execute: boolean, activityId?: string) {
    return withApi(api => LogicFrameModel.askSupplier(api, question, execute), activityId);
  }

  static collect(program: Program) {
    return withApi(api => api.logicframe.collect(program));
  }
}
