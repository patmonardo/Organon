import type { StudioApi } from '../api.generated';
import type { CorpusQuery } from '@/data/pinakes/hub-corpus';
import type { HubQuery } from '@/data/pinakes/hubs';
import { contextFromFactTrace } from '@sdk/sdsl/fact-trace';
import { lesson, selection } from '@/data/baseframe';
import { previewForm } from '@sdk/sdsl/form-preview';
import { applicationScope } from '@sdk/execution/application-rest';
import type { StudioMonitor } from '../server/monitor';
import { framePort, frameTransport } from '../server/frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { hol } from '../server/finite-image';

export class BaseFrameModel {
  static load({ query }: PluginRequest) {
    const topic = query.topic === 'squares' ? query.topic : 'hubs';
    const word = typeof query.word === 'string' ? query.word.trim().slice(0, 80) : '';
    return { hol, topic, corpusWord: query.view === 'corpus' ? word || 'Hegel' : undefined,
      formdb: query.study === 'formdb', sdsl: query.view === 'sdsl' || query.view === 'species', localSdsl: query.source === 'local', bibframe: query.study === 'bibframe', showStudies: query.study === 'studies',
      transport: frameTransport() } as const;
  }

  static selection(study: unknown, row: unknown) {
    return selection(study ?? 'walks', row ?? '0');
  }

  static context(name: string | null, row: string | null) {
    const selected = this.selection(name, row);
    if (!selected) return;
    const { study, index } = selected;
    const { studies, notation } = lesson;
    const frame = studies[study];
    const context = contextFromFactTrace([{
      kind: 'baseframe.Observation',
      payload: frame,
      meta: { factStore: { store: 'BaseFrame', op: 'index', kind: study, ids: [frame.plan.result] } },
    }], { schema: { id: 'baseframe.study', name: 'BaseFrame study' } });
    return { source: 'recording', exemplar: '034', study, notation: notation[study], selectedRow: index, context };
  }

  static async findMentions(api: StudioApi, query: CorpusQuery) {
    const { readHubCorpus } = await import('@/data/pinakes/hub-corpus');
    return { ok: true as const, page: await readHubCorpus(api, query) };
  }

  static async findHubs(query: HubQuery) {
    const { browseCatalog } = await import('@/data/pinakes/hubs');
    return browseCatalog(query);
  }

  static async findAgents(search: string, page: number) {
    const { browseHubs } = await import('@/data/pinakes/bibframe');
    return browseHubs(search, page);
  }

  static async previewFormDB(host: string | null, monitor?: StudioMonitor, input?: unknown) {
    const { openSdsl, original } = await import('@/data/logic/sdsl');
    const port = framePort(host);
    const preview = await previewForm(monitor?.liveKernel(port) ?? port, {
      ...applicationScope(), program: (input === undefined ? original : openSdsl(input)).program,
    });
    const row = preview.givenForms?.[0];
    if (!row || !preview.logicBinding) throw new Error('Missing FormDB trace or governing SDSL');
    return { row, binding: preview.logicBinding };
  }

  static async checkHubs() {
    const { verifyHubs } = await import('../server/bibframe');
    try {
      return await verifyHubs() ? { ok: true } : { error: 'The current graph differs from the recording. Showing the saved results.' };
    } catch (e) {
      return { error: e instanceof Error ? e.message : 'Could not verify the saved study.' };
    }
  }
}

export type BaseFrameData = ReturnType<typeof BaseFrameModel.load>;
