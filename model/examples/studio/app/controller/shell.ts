import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/shell';
import { ShellView } from '@/view/shell';

export class ShellController {
  static async display(request: PluginRequest) {
    const view = new ShellView(await load(request));
    return view.display();
  }
}
