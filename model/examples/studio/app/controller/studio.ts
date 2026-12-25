import type { studioApi } from '@/model/plugin-api';

export abstract class StudioController {
  // Keep the session and transport on the server. Each Plugin binds its own
  // generated method so the client can only supply that method's program.
  protected static async withApi<T>(run: (api: ReturnType<typeof studioApi>) => Promise<T>, activityId?: string) {
    const { cookies, headers } = await import('next/headers');
    const { activeMonitor, sessionCookie } = await import('@/model/monitor');
    const { studioApi } = await import('@/model/plugin-api');
    const host = (await headers()).get('host');
    const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
    try {
      return await run(studioApi({ host, monitor, activityId }));
    } catch (error) {
      return { ok: false as const, error: { message: error instanceof Error ? error.message : 'Studio operation failed' } };
    }
  }
}
