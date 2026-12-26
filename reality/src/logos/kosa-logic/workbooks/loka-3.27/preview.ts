import { fileURLToPath } from 'node:url';
import { folder, readProjection } from './projection';

const { topic } = readProjection(fileURLToPath(new URL('../../../../../../', import.meta.url)));

console.log(`// Generated from ${folder}. Edit the Markdown sources.
export const loka327 = ${JSON.stringify(topic, null, 2)} as const;`);
