import type { Task, Plan } from '../../automation';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { AutomationModel } from '@/model/automation';
import { AutomationView } from '@/view/automation';
import { withApi } from '@/server/with-api';
import { generate, run } from '@/(controller)/automation/actions';

export class AutomationController {
  static async display(_request: PluginRequest) {
    const view = new AutomationView({ ...await AutomationModel.load(), generate, run });
    return view.display();
  }

  static generate(task: Task) {
    return withApi(async api => ({ ok: true as const, plan: await api.automation.generate(task) }));
  }

  static run(plan: Plan) {
    return withApi(api => api.automation.run(plan));
  }
}
