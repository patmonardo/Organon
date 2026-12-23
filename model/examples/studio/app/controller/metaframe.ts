import type { Program } from '@sdk/sdsl/metaframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/metaframe';
import { MetaFrameView } from '@/view/metaframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/metaframe/actions';

export type MetaFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class MetaFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new MetaFrameView({ ...await load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return this.withApi(api => api.metaframe.collect(program));
  }
}
