import type { Operation } from '@/data/metaframe/maxima';
import type { Program } from '@sdk/sdsl/metaframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { MetaFrameModel } from '@/model/metaframe';
import { MetaFrameView } from '@/view/metaframe';
import { withApi } from '@/server/with-api';
import { collect, frameComponents, maxima } from '@/(controller)/metaframe/actions';
import { collect as collectBase } from '@/(controller)/baseframe/actions';

export class MetaFrameController {
  static display(request: PluginRequest) {
    const view = new MetaFrameView({ ...MetaFrameModel.load(request), collect, collectBase, frameComponents, maxima });
    return view.display();
  }

  static async frameComponents() {
    const { headers } = await import('next/headers');
    return MetaFrameModel.frameComponents((await headers()).get('host'));
  }

  static maxima(source: string, formula: string, op: Operation) {
    return MetaFrameModel.maxima(source, formula, op);
  }

  static collect(program: Program) {
    return withApi(api => api.metaframe.collect(program));
  }
}
