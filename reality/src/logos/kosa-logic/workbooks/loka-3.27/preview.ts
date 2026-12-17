import { folder, topic } from './projection';

console.log(`// Generated from ${folder}. Edit the Markdown sources.
export const loka327 = ${JSON.stringify(topic, null, 2)} as const;`);
