import type { Program } from '@sdk/sdsl/baseframe';
import { contextFromFactTrace } from '@sdk/sdsl/fact-trace';
import { load, notation, selection, studies } from '@/model/baseframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { BaseFrameView } from '@/view/baseframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/baseframe/actions';

export type BaseFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class BaseFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const view = new BaseFrameView({ ...await load(request), collect });
    return view.display();
  }

  static context(request: Request) {
    const params = new URL(request.url).searchParams;
    const selected = selection(params.get('study') ?? 'walks', params.get('row') ?? '0');
    if (!selected) return Response.json({ error: 'Unknown BaseFrame study or result row.' }, { status: 400 });

    const { study, index } = selected;
    const frame = studies[study];
    const context = contextFromFactTrace([{
      kind: 'baseframe.Observation',
      payload: frame,
      meta: { factStore: { store: 'BaseFrame', op: 'index', kind: study, ids: [frame.plan.result] } },
    }], { schema: { id: 'baseframe.study', name: 'BaseFrame study' } });
    return Response.json({ source: 'recording', exemplar: '034', study, notation: notation[study], selectedRow: index, context });
  }

  static collect(program: Program) {
    return this.withApi(api => api.baseframe.collect(program));
  }
}
