import { readFileSync, writeFileSync } from 'node:fs';
import { agentLibrarySource, collectionsRouterSource } from './src/generator/agent';

const outputs = {
  './src/sdsl/agent.generated.ts': agentLibrarySource(),
  '../gds/src/applications/collections/direct/mod.rs': collectionsRouterSource(),
};

const check = process.argv.includes('--check');
for (const [path, source] of Object.entries(outputs)) {
  const file = new URL(path, import.meta.url);
  if (check) {
    if (readFileSync(file, 'utf8') !== source) throw new Error('Regenerate ' + path);
  } else {
    writeFileSync(file, source);
  }
}
