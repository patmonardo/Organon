import type { PluginRequest } from '@sdk/sdsl/idea';
import { LogicModel } from '@/model/logic';
import { LogicView } from '@/view/logic';

export class LogicController {
  static async display(request: PluginRequest) {
    return new LogicView(await LogicModel.load(request)).display();
  }
}
