import type { Program } from '@sdk/sdsl/logicframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { LogicFrameModel } from '@/model/logicframe';
import { LogicFrameView } from '@/view/logicframe';
import { withApi } from '@/server/with-api';
import { checkDhatu, parseDhatu, collect, frameComponents, askSupplier, tokenize } from '@/(controller)/logicframe/actions';

export class LogicFrameController {
  static display(request: PluginRequest) {
    const view = new LogicFrameView({ ...LogicFrameModel.load(request), checkDhatu, parseDhatu, collect, frameComponents, askSupplier, tokenize });
    return view.display();
  }

  static frameComponents(host: string | null) {
    return LogicFrameModel.frameComponents(host);
  }

  static parseDhatu(host: string | null, draft: unknown) {
    return LogicFrameModel.parseDhatu(host, draft);
  }

  static checkDhatu(host: string | null, draft: unknown) {
    return LogicFrameModel.checkDhatu(host, draft);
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
