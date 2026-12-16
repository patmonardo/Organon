import type { KernelPort } from '../../../../logic/src/absolute/core/kernel-port';
import { GdsTsjsonResponseSchema } from '../../../../logic/src/schema/tsjson';
import { z } from 'zod';

const request = z.looseObject({
  facade: z.string().min(1).optional(),
  op: z.string().min(1),
});

/** A local Application Server already running in a separate process. */
export function connectApplicationServer(signal?: AbortSignal): KernelPort {
  const token = process.env.ORGANON_APP_TOKEN;
  if (!token) throw new Error('Set ORGANON_APP_TOKEN to the local Application Server token.');
  const port = z.coerce.number().int().min(1).max(65535).parse(process.env.ORGANON_APP_PORT ?? 8080);
  const base = `http://127.0.0.1:${port}/v0.3`;
  return {
    name: 'applications-rest',
    async run({ input }) {
      const { facade, op, ...params } = request.parse(input);
      if (!facade && Object.keys(params).length) {
        throw new Error('REST session observations accept no parameters.');
      }
      const path = (facade ? [facade, op] : [op]).map(encodeURIComponent).join('/');
      const response = await fetch(`${base}/${path}`, {
        method: facade ? 'POST' : 'GET',
        headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' },
        body: facade ? JSON.stringify(params) : undefined,
        redirect: 'error', cache: 'no-store', signal,
      });
      const result = GdsTsjsonResponseSchema.parse(await response.json());
      return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
    },
  };
}
