import { readFile } from 'node:fs/promises';
import { createServer, type Server } from 'node:http';
import { extname, join, normalize, sep } from 'node:path';

export const PORT = 4410;

const ROOT = join(import.meta.dirname, 'page');

const TYPES: Record<string, string> = {
  '.css': 'text/css',
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.toml': 'text/plain',
  '.wasm': 'application/wasm',
  '.wav': 'audio/wav',
  '.ogg': 'audio/ogg',
  '.webp': 'image/webp',
};

/**
 * Serves the files of the folder on 127.0.0.1 at the port, or at a free port if the port is 0,
 * and gives the server when it listens.
 */
export const serveFolder = async (root: string, port: number): Promise<Server> => {
  const server = createServer((request, response) => {
    const path = new URL(request.url ?? '/', 'http://localhost').pathname;
    const servedPath = root === ROOT && path.startsWith('/game/assets/') ? `/build${path}` : path;
    const file = normalize(join(root, servedPath === '/' ? 'index.html' : servedPath));
    if (!file.startsWith(root + sep)) {
      response.writeHead(403).end();
      return;
    }
    readFile(file).then(
      (body) => {
        response.writeHead(200, {
          'content-type': TYPES[extname(file)] ?? 'application/octet-stream',
        });
        response.end(body);
      },
      () => response.writeHead(404).end(),
    );
  });
  await new Promise<void>((resolve) => {
    server.listen(port, '127.0.0.1', resolve);
  });
  return server;
};

/** Serves the test page folder while the tests run, and gives the function that stops it. */
export default async function serve(): Promise<() => Promise<void>> {
  const server = await serveFolder(ROOT, PORT);
  return () =>
    new Promise((resolve, reject) => {
      server.close((error) => (error ? reject(error) : resolve()));
    });
}
