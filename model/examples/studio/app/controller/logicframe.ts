import type { Program } from '@sdk/sdsl/logicframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/logicframe';
import { LogicFrameView } from '@/view/logicframe';
import { StudioController } from './studio';
import { interpretSupplier, runSupplier } from '@/data/metaframe/supplier-questions';
import { collect, askSupplier } from '@/(controller)/logicframe/actions';

export type LogicFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
  askSupplier: typeof askSupplier;
};

export class LogicFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new LogicFrameView({ ...await load(request), collect, askSupplier });
    return view.display();
  }

  static askSupplier(question: string, execute: boolean) {
    return this.withApi(async api => {
      const plan = await interpretSupplier(api, question);
      const evidence = execute === true ? await runSupplier(api, plan) : undefined;
      return { ok: true as const, plan, evidence };
    });
  }

  static collect(program: Program) {
    return this.withApi(api => api.logicframe.collect(program));
  }
}
