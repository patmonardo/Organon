import type { CorpusQuery } from '@/data/pinakes/hub-corpus';
import type { HubQuery } from '@/data/pinakes/hubs';
import type { Program } from '@sdk/sdsl/baseframe';
import { redirect } from 'next/navigation';
import { BaseFrameModel } from '@/model/baseframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { BaseFrameView } from '@/view/baseframe';
import { withApi } from '@/server/with-api';
import { collect } from '@/(controller)/baseframe/actions';

export class BaseFrameController {
  static display(request: PluginRequest) {
    const { study, row } = request.query;
    if (study === 'walks' || study === 'surprisal' || (!study && row !== undefined)) {
      const selected = BaseFrameModel.selection(study, row);
      redirect('/logicframe?study=' + (selected?.study ?? 'walks') + '&row=' + (selected?.index ?? 0));
    }
    const view = new BaseFrameView({ ...BaseFrameModel.load(request), collect });
    return view.display();
  }

  static context(request: Request) {
    const params = new URL(request.url).searchParams;
    const context = BaseFrameModel.context(params.get('study'), params.get('row'));
    return context ? Response.json(context)
      : Response.json({ error: 'Unknown BaseFrame study or result row.' }, { status: 400 });
  }

  static findMentions(query: CorpusQuery) {
    return withApi(api => BaseFrameModel.findMentions(api, query));
  }

  static findHubs(query: HubQuery) {
    return BaseFrameModel.findHubs(query);
  }

  static findAgents(search: string, page: number) {
    return BaseFrameModel.findAgents(search, page);
  }

  static async previewFormDB(input?: unknown) {
    const { headers, cookies } = await import('next/headers');
    const { activeMonitor, sessionCookie } = await import('@/server/monitor');
    const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
    return BaseFrameModel.previewFormDB((await headers()).get('host'), monitor, input);
  }

  static async checkHubs() {
    const { headers } = await import('next/headers');
    const { localHost } = await import('@/server/monitor');
    if (!localHost((await headers()).get('host'))) return { error: 'Open Studio on localhost to collect the Parquet graph.' };
    return BaseFrameModel.checkHubs();
  }

  static collect(program: Program) {
    return withApi(api => api.baseframe.collect(program));
  }
}
