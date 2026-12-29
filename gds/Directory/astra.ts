import { serveDirectory } from './server.js';

if (process.argv.length !== 3 || process.argv[2] !== 'server') {
  console.error('Usage: tsx astra server');
  process.exit(1);
}

serveDirectory(13387, 'Organon Directory · Astra');
