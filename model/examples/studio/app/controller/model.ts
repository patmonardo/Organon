import type { PluginRequest } from '@sdk/sdsl/idea';
import { ModelerModel } from '@/model/model';
import { ModelerView } from '@/view/model';

export class ModelerController {
  static async display(request: PluginRequest) {
    return new ModelerView(await ModelerModel.load(request)).display();
  }
}
