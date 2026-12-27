import { runKernelCli } from '@sdk/execution/kernel-cli';
import { resolve } from 'node:path';

export function runCli(input: unknown): Promise<unknown> {
  // The host supplies the Rust executable at runtime. Exclude both path resolution
  // and process launch so Next traces neither the debug binary nor the workspace.
  const binary = process.env.ORGANON_TSJSON_CLI
    || resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/tsjson_cli');
  return runKernelCli(binary, input);
}
