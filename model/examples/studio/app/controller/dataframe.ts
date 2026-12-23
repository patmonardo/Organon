import type { Program } from '@sdk/sdsl/dataframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/dataframe';
import { DataFrameView } from '@/view/dataframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/dataframe/actions';

export type DataFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class DataFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new DataFrameView({ ...await load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return this.withApi(api => api.dataframe.collect(program));
  }
}
