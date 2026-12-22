import { execFileSync, spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import type { KernelPort } from '@absolute/core';
import { GdsTsjsonResponseSchema } from '@schema';

// Resolve workspace root from src/examples to repo root (../../..)
const WORKSPACE_ROOT = resolve(
  fileURLToPath(new URL('../..', import.meta.url)),
);

/**
 * Invoke the Rust TSJSON CLI and Zod-validate the response.
 */
export function tsjsonInvoke(req: unknown): unknown {
  const requestJson = JSON.stringify(req);
  const out = execFileSync(
    'cargo',
    ['run', '-q', '-p', 'gds', '--bin', 'tsjson_cli', '--', requestJson],
    { cwd: WORKSPACE_ROOT, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] },
  );
  const parsed = JSON.parse(out) as unknown;
  if (Array.isArray(parsed))
    return parsed.map((x) => GdsTsjsonResponseSchema.parse(x));
  return GdsTsjsonResponseSchema.parse(parsed);
}

/** A kernel session: a KernelPort the caller closes when done. */
export type KernelSession = KernelPort & { close(): void };

/**
 * Open a kernel session: one `tsjson_cli --session` process that answers one
 * JSON request per line. The kernel's in-memory catalog lives as long as the
 * session, so a graph put in one call is there for the next. This is the
 * transport the Agent's client (`createAbsoluteFormClient`) runs on here.
 */
export function openKernelSession(): KernelSession {
  const child = spawn(
    'cargo',
    ['run', '-q', '-p', 'gds', '--bin', 'tsjson_cli', '--', '--session'],
    {
      cwd: WORKSPACE_ROOT,
      // Kernel logs go to stderr; GDS_KERNEL_LOG=1 shows them.
      stdio: ['pipe', 'pipe', process.env.GDS_KERNEL_LOG ? 'inherit' : 'ignore'],
    },
  );
  const waiting: Array<{
    resolve: (line: string) => void;
    reject: (error: Error) => void;
  }> = [];
  createInterface({ input: child.stdout }).on('line', (line) =>
    waiting.shift()?.resolve(line),
  );
  child.on('exit', (code) => {
    for (const call of waiting.splice(0))
      call.reject(new Error(`kernel session ended (exit ${code})`));
  });

  return {
    name: 'tsjson-session', mode: 'live',
    run(request) {
      return new Promise((resolveRun, rejectRun) => {
        waiting.push({
          resolve: (line) => {
            try {
              const response = GdsTsjsonResponseSchema.parse(JSON.parse(line));
              resolveRun(
                response.ok
                  ? { ok: true, output: response.data }
                  : { ok: false, error: response.error },
              );
            } catch (error) {
              rejectRun(error as Error);
            }
          },
          reject: rejectRun,
        });
        child.stdin.write(`${JSON.stringify(request.input)}\n`);
      });
    },
    close() {
      child.stdin.end();
    },
  };
}

/** The session every example runs as. */
export const exampleSession = {
  user: { username: 'alice', isAdmin: true },
  databaseId: 'db1',
};
