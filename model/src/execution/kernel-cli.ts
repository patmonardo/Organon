import { execFile } from 'node:child_process';
import { GdsTsjsonResponseSchema, GdsFormOperations, kernelApplicationAddress, type KernelPort } from '@organon/logic';
import { directCollectionOp } from './direct-collect';

export function runKernelCli(binary: string, input: unknown): Promise<unknown> {
  return new Promise((accept, reject) => {
    const child = execFile(/* turbopackIgnore: true */ binary, [], { timeout: 15000, maxBuffer: 12 * 1024 * 1024, encoding: 'utf8' },
      (error, stdout) => {
        if (error) {
          reject(new Error(error.code === 'ENOENT'
            ? 'Build the Kernel with cargo build -p gds --bin tsjson_cli or set ORGANON_TSJSON_CLI.'
            : 'Unable to run tsjson_cli.'));
          return;
        }
        try { accept(JSON.parse(stdout)); } catch (cause) { reject(cause); }
      });
    child.stdin?.on('error', (error: NodeJS.ErrnoException) => { if (error.code !== 'EPIPE') reject(error); });
    child.stdin?.end(JSON.stringify(input));
  });
}

export function cliFramePort(runCli: (input: unknown) => Promise<unknown>): KernelPort {
  return {
    name: 'tsjson_cli', mode: 'live',
    async run(request) {
      const address = kernelApplicationAddress(request);
      const form = address?.facade === 'form_eval' ? address.op : undefined;
      const op = form === 'preview' || form === 'catalog'
        ? GdsFormOperations[form].parse(request.input).op : directCollectionOp(request);
      if (!op) throw new Error('Expected a Frame collection, Form catalog or Form preview request.');
      const result = GdsTsjsonResponseSchema.parse(await runCli(request.input));
      if (result.op !== op) throw new Error('Unexpected Kernel operation');
      return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
    },
  };
}
