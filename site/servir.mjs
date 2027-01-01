#!/usr/bin/env node
// Sert site/dist/ en local, avec les en-têtes que Caddy enverra en ligne : une page qui
// enfreint la politique de sécurité casse ici, dans le navigateur, avant la mise en ligne.
//
//   node site/servir.mjs                 # http://localhost:4600
//   node site/servir.mjs --port 4700
//   node site/servir.mjs --lan           # écoute sur toutes les interfaces, pour un essai
//                                        # depuis le Mac ou le PC du réseau local
//
// Aucune dépendance. Ne construit pas : `node site/construire.mjs` d'abord.

import { createServer } from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const ICI = dirname(fileURLToPath(import.meta.url));

/** Les en-têtes de sécurité du site ; deploy/mise-en-ligne.sh écrit les mêmes dans Caddy. */
export const ENTETES = {
  'Content-Security-Policy':
    "default-src 'self'; img-src 'self' data:; base-uri 'self'; form-action 'none'; frame-ancestors 'none'",
  'X-Content-Type-Options': 'nosniff',
  'Referrer-Policy': 'strict-origin-when-cross-origin',
  'Cache-Control': 'no-cache',
};

const TYPES = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json', '.xml': 'application/xml', '.txt': 'text/plain; charset=utf-8',
  '.webp': 'image/webp', '.jpg': 'image/jpeg', '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2',
  '.mp4': 'video/mp4',
};

export function serveur(dossier = join(ICI, 'dist')) {
  return createServer(async (req, res) => {
    const chemin = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    let fichier = normalize(join(dossier, chemin));
    if (fichier !== dossier && !fichier.startsWith(dossier + sep)) { res.writeHead(400).end(); return; }
    try {
      if ((await stat(fichier)).isDirectory()) {
        if (!chemin.endsWith('/')) { res.writeHead(301, { Location: chemin + '/' }).end(); return; }
        fichier = join(fichier, 'index.html');
      }
      const contenu = await readFile(fichier);
      res.writeHead(200, { ...ENTETES, 'Content-Type': TYPES[extname(fichier)] || 'application/octet-stream' });
      res.end(contenu);
    } catch {
      const page = await readFile(join(dossier, '404.html')).catch(() => Buffer.from('404'));
      res.writeHead(404, { ...ENTETES, 'Content-Type': TYPES['.html'] });
      res.end(page);
    }
  });
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const i = process.argv.indexOf('--port');
  const port = i > 0 ? Number(process.argv[i + 1]) : 4600;
  const hote = process.argv.includes('--lan') ? '0.0.0.0' : '127.0.0.1';
  serveur().listen(port, hote, () => console.log(`Aperçu : http://${hote === '0.0.0.0' ? '<cette machine>' : 'localhost'}:${port}/`));
}
