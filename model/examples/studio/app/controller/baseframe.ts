import type { Program } from '@sdk/sdsl/baseframe';
import { BaseFrameModel } from '@/model/baseframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { BaseFrameView } from '@/view/baseframe';
import { withApi } from '@/server/with-api';
import { collect } from '@/(controller)/baseframe/actions';

export class BaseFrameController {
  static display(request: PluginRequest) {
    const view = new BaseFrameView({ ...BaseFrameModel.load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return withApi(api => api.baseframe.collect(program));
  }
}
