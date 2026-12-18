// Rend la couverture de l'article LinkedIn : couverture.html → images/00-couverture.jpg,
// 1920 × 1080. Le dépôt est servi en HTTP le temps du rendu : en file://, Chromium ne
// charge pas les polices du site.
//
//   node /home/yves/git/capture-craft/docs/article-linkedin/couverture/rendre.mjs
//
// Demande puppeteer-core installé en global et Chromium (CHROMIUM, sinon /usr/bin/chromium).
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { execSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { dirname, extname, join, normalize, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const depot = resolve(ici, '../../..');
const sortie = join(ici, '../images/00-couverture.jpg');

const types = {
  '.html': 'text/html; charset=utf-8',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
};

const serveur = createServer(async (req, res) => {
  const chemin = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname));
  const fichier = join(depot, chemin);
  if (!fichier.startsWith(depot + '/')) { res.writeHead(403).end(); return; }
  try {
    const corps = await readFile(fichier);
    res.writeHead(200, { 'content-type': types[extname(fichier)] ?? 'application/octet-stream' }).end(corps);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ok) => serveur.listen(0, '127.0.0.1', ok));
const port = serveur.address().port;

const require = createRequire(join(execSync('npm root -g').toString().trim(), 'x.js'));
const puppeteer = require('puppeteer-core');
const navigateur = await puppeteer.launch({
  executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium',
  args: ['--no-sandbox', '--font-render-hinting=none'],
});
try {
  const page = await navigateur.newPage();
  const echecs = [];
  page.on('response', (r) => { if (r.status() >= 400 && !r.url().endsWith('/favicon.ico')) echecs.push(`${r.status()} ${r.url()}`); });
  await page.setViewport({ width: 1920, height: 1080, deviceScaleFactor: 1 });
  await page.goto(`http://127.0.0.1:${port}/docs/article-linkedin/couverture/couverture.html`, { waitUntil: 'networkidle0' });
  await page.evaluate(() => document.fonts.ready);
  const polices = await page.evaluate(() => [...document.fonts].filter((f) => f.status !== 'loaded').map((f) => f.family));
  if (echecs.length || polices.length) {
    throw new Error(`ressource manquante : ${[...echecs, ...polices].join(', ')}`);
  }
  await page.screenshot({ path: sortie, type: 'jpeg', quality: 92 });
  console.log(sortie);
} finally {
  await navigateur.close();
  serveur.close();
}
