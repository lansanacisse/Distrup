// Sert `apps/web/dist` comme GitHub Pages : sous un préfixe, avec redirection
// des dossiers et 404.html. Pour les essais et les tests uniquement.
//
//   node scripts/serve-static.mjs [--base=/Distrup/] [--port=4173]
import { createServer } from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const option = (name, fallback) => process.argv
  .find((arg) => arg.startsWith(`--${name}=`))?.split('=')[1] ?? fallback;
const base = option('base', '/');
const port = Number(option('port', '4173'));
const root = join(dirname(fileURLToPath(import.meta.url)), '../apps/web/dist');

const types = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css',
  '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.woff2': 'font/woff2',
};

createServer(async (request, response) => {
  const send = async (status, file) => {
    const body = await readFile(file);
    response.writeHead(status, { 'content-type': types[extname(file)] ?? 'application/octet-stream' });
    response.end(body);
  };
  try {
    const { pathname, search } = new URL(request.url, 'http://localhost');
    if (!pathname.startsWith(base)) return await send(404, join(root, '404.html'));
    const file = normalize(join(root, decodeURIComponent(pathname.slice(base.length))));
    if (file !== root && !file.startsWith(root + sep) && file !== root + sep) {
      return await send(404, join(root, '404.html'));
    }
    const info = await stat(file).catch(() => null);
    if (info?.isDirectory()) {
      if (!pathname.endsWith('/')) {
        response.writeHead(301, { location: `${pathname}/${search}` });
        return response.end();
      }
      const index = join(file, 'index.html');
      const found = await stat(index).catch(() => null);
      return found ? await send(200, index) : await send(404, join(root, '404.html'));
    }
    return info ? await send(200, file) : await send(404, join(root, '404.html'));
  } catch {
    response.writeHead(500).end();
  }
}).listen(port, '127.0.0.1', () => console.log(`http://127.0.0.1:${port}${base}`));
