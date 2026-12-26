import { localHost } from './monitor';
import { execFile } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { z } from 'zod';
import { draftSchema, grammarSchema, readDhatu, replySchema, treeSchema } from '../data/logicframe/dhatu';

export function dhatuSource(root: string) {
  const file = resolve(/* turbopackIgnore: true */ root, 'reality/src/logos/kosa-logic/01-dhatu/VAK_1.01.md');
  return readDhatu(readFileSync(/* turbopackIgnore: true */ file, 'utf8'));
}

let running = 0;

export function runDhatu(root: string, host: string | null, request: unknown) {
  return evaluate(root, host, request, draftSchema, replySchema);
}

export function parseDhatu(root: string, host: string | null, request: unknown) {
  return evaluate(root, host, request, grammarSchema, treeSchema);
}

// Only validated Form values cross stdin. The script and source path stay on the server.
async function evaluate<T>(root: string, host: string | null, request: unknown, schema: z.ZodType,
  response: z.ZodType<T>): Promise<T | { ok: false; error: string }> {
  if (!localHost(host)) return { ok: false, error: 'Open this study from local Studio.' };
  const input = schema.safeParse(request);
  if (!input.success) return { ok: false, error: 'Check the size and content of ' + input.error.issues[0].path.join('.') + '.' };
  if (running >= 2) return { ok: false, error: 'Both local evaluators are busy. Try again shortly.' };
  running++;
  try {
    const script = resolve(/* turbopackIgnore: true */ root, 'model/examples/studio/app/server/dhatu.py');
    const stdout = await new Promise<string>((accept, reject) => {
      const child = execFile('python3', ['-I', '-B', script], {
        timeout: 8000, maxBuffer: 512 * 1024, killSignal: 'SIGKILL',
        env: { NODE_ENV: process.env.NODE_ENV, PATH: process.env.PATH, HOME: process.env.HOME, OPENBLAS_NUM_THREADS: '1' },
      }, (error, output) => error ? reject(error) : accept(output));
      child.stdin?.on('error', reject);
      child.stdin?.end(JSON.stringify(input.data));
    });
    return response.parse(JSON.parse(stdout));
  } catch (error) {
    const limited = error && typeof error === 'object' && ('killed' in error && error.killed ||
      'code' in error && error.code === 'ERR_CHILD_PROCESS_STDIO_MAXBUFFER');
    return { ok: false, error: limited ? 'The study exceeded the time or output limit. Simplify the input.'
      : 'The reference check failed. Check local Python 3 and NLTK availability.' };
  } finally {
    running--;
  }
}
