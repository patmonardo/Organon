import { writeFileSync } from 'node:fs';
import { agentLibrarySource } from './src/generator/agent';

writeFileSync(new URL('./src/sdsl/agent.generated.ts', import.meta.url), agentLibrarySource());
