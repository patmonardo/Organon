import { existsSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { runtimeSources } from '../template/runtime';
import { installSources } from './files';

// A separate pass over an existing Application. The Plugin selection belongs to the Application.
export function generateRuntime(directory: string, options: { check?: boolean } = {}) {
  const root = resolve(directory);
  for (const file of ['package.json', 'tsconfig.json', 'app/components.ts']) {
    if (!existsSync(join(root, file))) throw new Error(`Expected an Organon Application. Missing ${file} in ${root}`);
  }
  return installSources(root, runtimeSources(), 'runtime', options.check ?? false);
}
