import type { studioApi } from './plugin-api';

export function frameTransport() {
  return process.env.ORGANON_APP_TOKEN ? 'Application Server' : 'tsjson_cli';
}

// Keep the session and transport on the server. Each Plugin binds its own
// generated method so the client can only supply that method's program.
export async function studioAction<T>(run: (api: ReturnType<typeof studioApi>) => Promise<T>) {
  const { cookies, headers } = await import('next/headers');
  const { activeMonitor, sessionCookie } = await import('./monitor');
  const { studioApi } = await import('./plugin-api');
  const host = (await headers()).get('host');
  const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
  try {
    return await run(studioApi({ host, monitor }));
  } catch (error) {
    return { ok: false as const, error: { message: error instanceof Error ? error.message : 'Studio operation failed' } };
  }
}

export const collectFrame = studioAction;
