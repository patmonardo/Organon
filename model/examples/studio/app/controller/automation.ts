import type { Task, Plan } from '../../automation';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/automation';
import { AutomationView } from '@/view/automation';
import { StudioController } from './studio';
import { generate, run } from '@/(controller)/automation/actions';

export type AutomationModel = Awaited<ReturnType<typeof load>> & {
  generate: typeof generate;
  run: typeof run;
};

export class AutomationController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new AutomationView({ ...await load(request), generate, run });
    return view.display();
  }

  static generate(task: Task) {
    return this.withApi(async api => ({ ok: true as const, plan: await api.generator.automation(task) }));
  }

  static run(plan: Plan) {
    return this.withApi(api => api.automation.run(plan));
  }
}
