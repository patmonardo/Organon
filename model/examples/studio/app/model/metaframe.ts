import type { PluginRequest } from '@sdk/sdsl/idea';
import { load as loadBaseFrame } from './baseframe';

// Only the recorded rows and their initial selection enter the browser study.
export function load(request: PluginRequest) {
  const { studies, initial, showStudies, transport } = loadBaseFrame(request);
  return { initial, showStudies, transport, collect, walks: studies.walks.rows, estimates: studies.surprisal.rows };
}

export type MetaFrameModel = ReturnType<typeof load>;

export async function collect(program: import('@sdk/sdsl/metaframe').Program) {
  'use server';
  const { cookies, headers } = await import('next/headers');
  const { activeMonitor, sessionCookie } = await import('./monitor');
  const { studioApi } = await import('./plugin-api');
  const host = (await headers()).get('host');
  const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
  try {
    return await studioApi({ host, monitor }).metaframe.collect(program);
  } catch (error) {
    return { ok: false as const, error: { message: error instanceof Error ? error.message : 'Collection failed' } };
  }
}
