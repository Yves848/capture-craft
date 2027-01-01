#!/usr/bin/env node
// L'image que montre un lien partagé (og:image), par langue : l'ouverture de la page d'accueil,
// recomposée en 1200 × 630. Le titre, l'exemple et le fond viennent du site lui-même : une image
// refaite dit donc la même chose que lui. Le mode d'emploi est dans README.md, à côté.
//
//   node scripts/captures/partage.mjs [--sortie DOSSIER]
//
// Il faut Chromium et puppeteer-core (npm install --global puppeteer-core).

import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { ecrire, lireConfiguration } from '../../site/construire.mjs';
import { serveur } from '../../site/servir.mjs';

const RACINE = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const TAILLE = { width: 1200, height: 630 };

// Une messagerie réduit l'image à la largeur d'une bulle : le titre tient sur une ligne, en
// grand, et ce qui ne sert qu'à qui visite la page (boutons, note, bascule) s'en va.
const STYLE = `
  body > :not(main), main > :not(.ouverture), .annonce, .ouverture .lead, .ouvrir-actions, .ouverture__note,
  .basculer, .editeur__etat { display: none !important; }
  .ouverture { box-sizing: border-box; height: 630px; padding: 34px 0 0; overflow: hidden; }
  .ouverture .boite { max-width: none; padding: 0; }
  .ouverture .marque { display: flex; justify-content: center; font-size: 30px; text-decoration: none; }
  .ouverture .marque img { width: 46px; height: 46px; }
  .ouverture h1 { margin: 14px 0 0; font-size: 60px; white-space: nowrap; }
  .ouverture h1 br { display: none; }
  .ouverture__ecran { max-width: 800px; margin-top: 28px; }
  .editeur__toile { padding-bottom: 3.2cqi; }
`;

const { values: options } = parseArgs({ options: { sortie: { type: 'string', default: join(RACINE, 'site', 'actifs', 'images') } } });
const puppeteer = createRequire(join(execFileSync('npm', ['root', '--global'], { encoding: 'utf8' }).trim(), '/'))('puppeteer-core');

const dossier = mkdtempSync(join(tmpdir(), 'partage-cc-'));
const site = serveur(dossier);
let navigateur;
try {
  ecrire(dossier);
  await new Promise((pret) => site.listen(0, '127.0.0.1', pret));
  navigateur = await puppeteer.launch({ executablePath: process.env.CHROMIUM || '/usr/bin/chromium' });
  for (const langue of lireConfiguration().config.langues) {
    const page = await navigateur.newPage();
    // La politique du site refuse un style ajouté : on la lève ici, pour cette seule image.
    await page.setBypassCSP(true);
    await page.setViewport(TAILLE);
    const reponse = await page.goto(`http://127.0.0.1:${site.address().port}/${langue}/`, { waitUntil: 'networkidle0' });
    if (!reponse.ok()) throw new Error(`/${langue}/ répond ${reponse.status()}`);
    await page.addStyleTag({ content: STYLE });
    const debord = await page.evaluate(async () => {
      const titre = document.querySelector('.ouverture h1');
      titre.before(document.querySelector('.entete .marque'));
      titre.querySelector('br').replaceWith(' ');
      await document.fonts.ready;
      // Un titre plus long dans une langue sortirait du cadre sans rien dire.
      const texte = document.createRange();
      texte.selectNodeContents(titre);
      const { left, right } = texte.getBoundingClientRect();
      const bas = document.querySelector('.ouverture__ecran').getBoundingClientRect().bottom;
      return left < 40 || right > innerWidth - 40 || bas > innerHeight - 20 ? { left, right, bas } : null;
    });
    if (debord) throw new Error(`${langue} : le contenu sort de l'image, ${JSON.stringify(debord)}`);
    const chemin = join(resolve(options.sortie), `partage-${langue}.jpg`);
    await page.screenshot({ path: chemin, type: 'jpeg', quality: 88 });
    console.log(chemin);
    await page.close();
  }
} finally {
  await navigateur?.close();
  site.close();
  rmSync(dossier, { recursive: true, force: true });
}
