'use server';

import { cookies, headers } from 'next/headers';
import { applicationScope } from '@sdk/execution/application-rest';
import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { applications } from '@/server/applications';
import { loadDirectory } from '@/server/directory';
import { framePort } from '@/server/frame-port';
import { activeMonitor, localHost, sessionCookie } from '@/server/monitor';

type Command = 'activate' | 'deactivate' | 'refresh' | 'verify' | { key: string; label: string };

export async function control(command: Command) {
  const host = (await headers()).get('host');
  if (!localHost(host)) throw new Error('The Application Host requires local Studio.');
  const app = applications.directory;
  try {
    if (command === 'activate') await app.activate();
    else if (command === 'deactivate') await app.deactivate();
    else if (command === 'verify') {
      const { nodes, rows } = await loadDirectory();
      const verification = { nodes, links: rows.length, agreed: rows.filter(row => row.agrees).length };
      return { status: app.status(), verification };
    } else if (command !== 'refresh') {
      const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
      const port = framePort(host);
      const { collections } = createAgentApi(monitor?.liveKernel(port) ?? port);
      const result = await app.run('Resolve name', async api => {
        const resolution = await api.resolve(collections, applicationScope(), command);
        // Only installed Directory entries can supply a Studio destination.
        const matches = resolution.matches.map(row => {
          const node = api.directory.nodes.find(n =>
            n.id === row.path && n.label === row.kind && n.key === resolution.key);
          return { ...row, href: node?.href };
        });
        return { ...resolution, matches };
      });
      return { status: app.status(), result };
    }
    return { status: app.status() };
  } catch (error) {
    const message = error && typeof error === 'object' && 'message' in error ? String(error.message) : 'Application request failed.';
    return { status: app.status(), error: message };
  }
}
