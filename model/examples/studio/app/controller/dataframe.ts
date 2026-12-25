import type { Program } from '@sdk/sdsl/dataframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { DataFrameModel } from '@/model/dataframe';
import { DataFrameView } from '@/view/dataframe';
import { withApi } from '@/server/with-api';
import { collect } from '@/(controller)/dataframe/actions';

export class DataFrameController {
  static display(request: PluginRequest) {
    const view = new DataFrameView({ ...DataFrameModel.load(request), collect });
    return view.display();
  }

  static collect(program: Program) {
    return withApi(api => api.dataframe.collect(program));
  }
}
