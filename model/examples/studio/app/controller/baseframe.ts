import type { CorpusQuery } from '@/data/pinakes/hub-corpus';
import type { HubQuery } from '@/data/pinakes/hubs';
import type { Program } from '@sdk/sdsl/baseframe';
import { contextFromFactTrace } from '@sdk/sdsl/fact-trace';
import { redirect } from 'next/navigation';
import { load } from '@/model/baseframe';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { BaseFrameView } from '@/view/baseframe';
import { StudioController } from './studio';
import { collect } from '@/(controller)/baseframe/actions';

export type BaseFrameModel = Awaited<ReturnType<typeof load>> & {
  collect: typeof collect;
};

export class BaseFrameController extends StudioController {
  static async display(request: PluginRequest) {
    const { study, row } = request.query;
    if (study === 'walks' || study === 'surprisal' || (!study && row !== undefined)) {
      const { selection } = await import('@/data/baseframe');
      const selected = selection(study ?? 'walks', row ?? '0');
      redirect('/logicframe?study=' + (selected?.study ?? 'walks') + '&row=' + (selected?.index ?? 0));
    }
    const view = new BaseFrameView({ ...await load(request), collect });
    return view.display();
  }

  static async context(request: Request) {
    const { lesson, selection } = await import('@/data/baseframe');
    const params = new URL(request.url).searchParams;
    const selected = selection(params.get('study') ?? 'walks', params.get('row') ?? '0');
    if (!selected) return Response.json({ error: 'Unknown BaseFrame study or result row.' }, { status: 400 });

    const { study, index } = selected;
    const { studies, notation } = lesson;
    const frame = studies[study];
    const context = contextFromFactTrace([{
      kind: 'baseframe.Observation',
      payload: frame,
      meta: { factStore: { store: 'BaseFrame', op: 'index', kind: study, ids: [frame.plan.result] } },
    }], { schema: { id: 'baseframe.study', name: 'BaseFrame study' } });
    return Response.json({ source: 'recording', exemplar: '034', study, notation: notation[study], selectedRow: index, context });
  }

  static findMentions(query: CorpusQuery) {
    return this.withApi(async api => {
      const { readHubCorpus } = await import('@/data/pinakes/hub-corpus');
      return { ok: true as const, page: await readHubCorpus(api, query) };
    });
  }

  static async findHubs(query: HubQuery) {
    const { browseCatalog } = await import('@/data/pinakes/hubs');
    return browseCatalog(query);
  }

  static async findAgents(search: string, page: number) {
    const { browseHubs } = await import('@/data/pinakes/bibframe');
    return browseHubs(search, page);
  }

  static async checkHubs() {
    const { headers } = await import('next/headers');
    const { localHost } = await import('@/model/monitor');
    if (!localHost((await headers()).get('host'))) return { error: 'Open Studio on localhost to collect the Parquet graph.' };
    const { verifyHubs } = await import('@/data/pinakes/bibframe');
    try {
      return await verifyHubs() ? { ok: true } : { error: 'The current graph differs from the recording. Showing the saved results.' };
    } catch (e) {
      return { error: e instanceof Error ? e.message : 'Could not verify the saved study.' };
    }
  }

  static collect(program: Program) {
    return this.withApi(api => api.baseframe.collect(program));
  }
}
