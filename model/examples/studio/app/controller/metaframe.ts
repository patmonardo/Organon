import type { Program } from '@sdk/sdsl/metaframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/metaframe';
import { MetaFrameView } from '@/view/metaframe';
import { StudioController } from './studio';
import { collect, maxima } from '@/(controller)/metaframe/actions';
import { collect as collectBase } from '@/(controller)/baseframe/actions';

export type MetaFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
  maxima: typeof maxima;
  collectBase: typeof collectBase;
};

export class MetaFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new MetaFrameView({ ...await load(request), collect, collectBase, maxima });
    return view.display();
  }

  static collect(program: Program) {
    return this.withApi(api => api.metaframe.collect(program));
  }
}
