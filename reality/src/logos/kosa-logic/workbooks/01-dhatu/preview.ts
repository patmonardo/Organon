// Pass --agency for the complete Dhātu, Indriya and Loka 3.01–3.44 selection.
import { fileURLToPath } from 'node:url';
import { readKosa } from '../graph';

const root = fileURLToPath(new URL('../../../../../../', import.meta.url));
readKosa(root, process.argv.includes('--agency') ? 'agency' : 'opening')
  .then(({ graph }) => console.log(JSON.stringify(graph, null, 2)));
