import type { KernelPort } from '@organon/logic';
import { cliFramePort } from '@sdk/execution/kernel-cli';
import { runCli } from './cli';
import { livePort, localHost } from './monitor';

const cli = cliFramePort(runCli);

export function framePort(host: string | null) {
  if (!localHost(host)) throw new Error('Open Studio on localhost to collect a Frame.');
  return process.env.ORGANON_APP_TOKEN ? livePort : cli;
}

export function frameTransport() {
  return process.env.ORGANON_APP_TOKEN ? 'Kernel Application Server' : 'tsjson_cli';
}
