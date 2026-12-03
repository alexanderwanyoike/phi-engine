// SPIKE: serves a web build on 127.0.0.1 for a check in a real Chrome window.
// Usage: node spike/serve.ts <build folder> [port, default 4471]
import { resolve } from 'node:path';
import { serveFolder } from '../tests/web/serve.ts';

const [folder, port = '4471'] = process.argv.slice(2);
if (!folder) throw new Error('Give the folder of a web build.');
await serveFolder(resolve(folder), Number(port));
process.stdout.write(`http://127.0.0.1:${port}/?play\n`);
