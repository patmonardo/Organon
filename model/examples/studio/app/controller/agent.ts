import type { PluginRequest } from '@sdk/sdsl/idea';
import { AgentModel } from '@/model/agent';
import { AgentView } from '@/view/agent';

export class AgentController {
  static async display(request: PluginRequest) {
    return new AgentView(await AgentModel.load(request)).display();
  }
}
