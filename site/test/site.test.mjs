// Les gardes du site (ADR 0016). Ce qu'elles protègent casse en silence : une clé oubliée
// dans une langue, un lien mort, un script en ligne que la CSP bloquera en ligne et pas en
// local, un lien vers un exécutable alors qu'aucun n'est publié (ADR 0015).
//
//   node --test site/test/
//
// SITE_RACINE désigne un autre dossier site/ : c'est ainsi que chaque garde a été vue
// échouer, sur une copie jetable où le défaut qu'elle surveille avait été introduit.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, existsSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, posix } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const RACINE = process.env.SITE_RACINE || join(dirname(fileURLToPath(import.meta.url)), '..');
const { construire, ecrire, clesAPlat, lireConfiguration, icones, cheminDePage } = await import(pathToFileURL(join(RACINE, 'construire.mjs')).href);
const { ENTETES } = await import(pathToFileURL(join(RACINE, 'servir.mjs')).href);

const { config, dictionnaires } = lireConfiguration(RACINE);
const { fichiers } = construire(RACINE);
const pagesHtml = Object.entries(fichiers).filter(([chemin]) => chemin.endsWith('.html'));

function gabarits() {
  const dossiers = [join(RACINE, 'gabarits'), join(RACINE, 'gabarits', 'fragments')];
  return dossiers.flatMap((d) => readdirSync(d).filter((n) => n.endsWith('.html')).map((n) => readFileSync(join(d, n), 'utf8')));
}

/** Les attributs href et src d'une page, hors liens absolus vers d'autres sites. */
function liens(html) {
  return [...html.matchAll(/\s(?:href|src|poster)="([^"]*)"/g)].map((m) => m[1]);
}

/** Une page construite, ou celle qu'un dossier sert (index.html). */
function cible(depuis, lien) {
  const [chemin] = lien.split('#');
  if (chemin === '') return depuis;
  const base = chemin.startsWith('/') ? '' : posix.dirname(depuis) + '/';
  let r = posix.normalize(base + chemin).replace(/^\/+/, '');
  if (r === '.' || r === './') r = '';
  if (r === '' || r.endsWith('/')) r += 'index.html';
  return r;
}

const ACTIFS = join(RACINE, 'actifs');
function existe(chemin) {
  if (chemin in fichiers) return true;
  return chemin.startsWith('actifs/') && existsSync(join(ACTIFS, chemin.slice('actifs/'.length)));
}

test('chaque langue a exactement les clés de la langue source', () => {
  const source = new Set(clesAPlat(dictionnaires[config.langueSource]));
  for (const langue of config.langues) {
    const cles = new Set(clesAPlat(dictionnaires[langue]));
    const manquantes = [...source].filter((c) => !cles.has(c));
    const enTrop = [...cles].filter((c) => !source.has(c));
    assert.deepEqual({ manquantes, enTrop }, { manquantes: [], enTrop: [] }, `dictionnaire ${langue}`);
  }
});

test('les pages attribuent Capture-Craft à yg-devworks dans chaque langue', () => {
  assert.equal(config.editeur, 'yg-devworks');
  for (const [chemin, html] of pagesHtml) {
    assert.ok(html.includes(`<meta name="author" content="${config.editeur}">`), chemin);
    if (chemin === 'index.html' || chemin === '404.html') continue;
    assert.ok(html.includes(`class="pied__signature">${config.editeur}</p>`), chemin);
    assert.ok(html.includes(`© 2026 ${config.editeur}`), chemin);
  }
});

test('aucune clé de dictionnaire ne dort', () => {
  const textes = [...gabarits(), readFileSync(join(RACINE, 'manuel.mjs'), 'utf8')].join('\n');
  const employees = new Set([...textes.matchAll(/\{\{t ([\w.-]+)\}\}/g)].map((m) => m[1]));
  const dormantes = clesAPlat(dictionnaires[config.langueSource])
    .filter((c) => !employees.has(c))
    // Lues par la construction elle-même, pas par un gabarit.
    .filter((c) => !/^pages\.\w+\.(chemin|titre|description)$/.test(c) && c !== 'langue.code');
  assert.deepEqual(dormantes, []);
});

test('chaque page existe dans chaque langue, plus la racine, la 404 et le plan du site', () => {
  for (const langue of config.langues) {
    for (const page of config.pages) {
      const segment = dictionnaires[langue].pages[page].chemin;
      const chemin = segment === '' ? `${langue}/index.html` : `${langue}/${segment}/index.html`;
      assert.ok(chemin in fichiers, chemin);
    }
  }
  for (const f of ['index.html', '404.html', 'sitemap.xml', 'robots.txt']) assert.ok(f in fichiers, f);
});

// Le titre est la ligne bleue des résultats de recherche (#310). La racine compte aussi : c'est
// elle que lit un moteur à l'adresse du site, et son titre ne doit pas être celui de /fr/.
test('chaque titre tient entre 15 et 65 caractères et n\'appartient qu\'à sa page', () => {
  const vus = new Map();
  const ecarts = [];
  for (const [chemin, html] of pagesHtml) {
    if (chemin === '404.html') continue; // jamais indexée
    const titre = (html.match(/<title>([^<]*)<\/title>/)?.[1] ?? '')
      .replace(/&#39;/g, "'").replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
    if (titre.length < 15 || titre.length > 65) ecarts.push(`${chemin} : « ${titre} » (${titre.length} caractères)`);
    if (vus.has(titre)) ecarts.push(`${chemin} : même titre que ${vus.get(titre)}`);
    vus.set(titre, chemin);
  }
  assert.deepEqual(ecarts, []);
});

test('chaque lien interne mène à une page, un actif ou une ancre qui existe', () => {
  const morts = [];
  for (const [chemin, html] of pagesHtml) {
    for (const lien of liens(html)) {
      if (/^(https?:|mailto:|data:)/.test(lien)) continue;
      const page = cible(chemin, lien);
      if (!existe(page)) { morts.push(`${chemin} → ${lien}`); continue; }
      const ancre = lien.split('#')[1];
      if (ancre && page.endsWith('.html') && !new RegExp(`\\sid="${ancre}"`).test(fichiers[page])) {
        morts.push(`${chemin} → ${lien} (ancre absente)`);
      }
    }
  }
  assert.deepEqual(morts, []);
});

test('chaque image du HTML possède une source non vide et un attribut alt', () => {
  for (const [chemin, html] of pagesHtml) {
    for (const [balise] of html.matchAll(/<img\b[^>]*>/g)) {
      assert.match(balise, /\ssrc="[^"\s]+"/, `${chemin} : ${balise}`);
      assert.match(balise, /\salt="[^"]*"/, `${chemin} : ${balise}`);
    }
  }
});

/** Largeur et hauteur d'un JPEG, lues dans son premier segment SOF. */
function tailleJpeg(octets) {
  assert.equal(octets.readUInt16BE(0), 0xffd8, 'pas un JPEG');
  for (let i = 2; i < octets.length; i += 2 + octets.readUInt16BE(i + 2)) {
    const marqueur = octets[i + 1];
    if (marqueur >= 0xc0 && marqueur <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marqueur)) {
      return [octets.readUInt16BE(i + 7), octets.readUInt16BE(i + 5)];
    }
  }
  throw new Error('JPEG sans dimensions');
}

test('un lien partagé montre un aperçu, à la racine comme sur chaque page', () => {
  const origine = `https://${config.domaine}/`;
  for (const [chemin, html] of pagesHtml) {
    if (chemin === '404.html') continue;
    const metas = Object.fromEntries([...html.matchAll(/<meta (?:property|name)="((?:og|twitter):[\w:]+)" content="([^"]*)">/g)].map((m) => [m[1], m[2]]));
    for (const nom of ['og:title', 'og:description', 'og:image', 'og:image:alt']) assert.ok(metas[nom], `${chemin} : ${nom} manque`);
    assert.equal(metas['og:url'], origine + chemin.replace(/index\.html$/, ''), chemin);
    assert.equal(metas['twitter:card'], 'summary_large_image', chemin);
    // Une messagerie ne résout pas une adresse relative : elle n'afficherait rien, sans le dire.
    const langue = html.match(/<html lang="(\w+)"/)[1];
    assert.equal(metas['og:image'], `${origine}actifs/images/partage-${langue}.jpg`, chemin);
    const image = readFileSync(join(ACTIFS, 'images', `partage-${langue}.jpg`));
    assert.deepEqual(tailleJpeg(image), [1200, 630], chemin);
    assert.deepEqual([metas['og:image:width'], metas['og:image:height']], ['1200', '630'], chemin);
    assert.ok(image.length < 300_000, `partage-${langue}.jpg pèse ${image.length} octets : des messageries l'ignoreraient`);
  }
});

test('les versions d\'une page se désignent les unes les autres (hreflang)', () => {
  const origine = `https://${config.domaine}/`;
  const ecarts = [];
  for (const [chemin, html] of pagesHtml) {
    if (!/^[a-z]{2}\//.test(chemin)) continue;
    const ici = origine + chemin.replace(/index\.html$/, '');
    const alternatives = [...html.matchAll(/<link rel="alternate" hreflang="([\w-]+)" href="([^"]+)">/g)];
    if (alternatives.filter(([, h]) => h !== 'x-default').length !== config.langues.length) {
      ecarts.push(`${chemin} : ${alternatives.length} alternatives`);
    }
    for (const [, langue, href] of alternatives) {
      if (langue === 'x-default') continue;
      const autre = fichiers[href.slice(origine.length) + 'index.html'];
      if (!autre) { ecarts.push(`${chemin} → ${href} : page absente`); continue; }
      if (!autre.includes(`href="${ici}"`)) ecarts.push(`${href} ne désigne pas ${ici}`);
    }
  }
  assert.deepEqual(ecarts, []);
});

test('chaque page donne sa propre adresse de référence, la racine comprise ; la 404 n\'en donne pas', () => {
  // La racine a son gabarit à elle : elle est restée sans adresse de référence quand toutes les
  // autres pages en avaient une (#312). La 404 est servie à n'importe quelle adresse.
  const ecarts = [];
  for (const [chemin, html] of pagesHtml) {
    const attendues = chemin === '404.html' ? [] : [`https://${config.domaine}/${chemin.replace(/index\.html$/, '')}`];
    const donnees = [...html.matchAll(/<link rel="canonical" href="([^"]*)">/g)].map((m) => m[1]);
    if (donnees.join() !== attendues.join()) ecarts.push(`${chemin} : ${donnees.join(', ') || 'absente'}`);
  }
  assert.deepEqual(ecarts, []);
});

test('aucun script ni style en ligne : la CSP les bloquerait en ligne', () => {
  const fautes = [];
  for (const [chemin, html] of pagesHtml) {
    for (const m of html.matchAll(/<script\b([^>]*)>/g)) {
      // Un bloc JSON-LD est une donnée : le navigateur ne l'exécute pas, la CSP ne le regarde pas.
      if (!/\ssrc=/.test(m[1]) && m[1] !== ' type="application/ld+json"') fautes.push(`${chemin} : <script> en ligne`);
    }
    if (/<style\b/.test(html)) fautes.push(`${chemin} : <style>`);
    if (/\sstyle="/.test(html)) fautes.push(`${chemin} : attribut style`);
    const evenement = html.match(/\son[a-z]+="/);
    if (evenement) fautes.push(`${chemin} : ${evenement[0].trim()}`);
    if (/javascript:/i.test(html)) fautes.push(`${chemin} : javascript:`);
  }
  assert.deepEqual(fautes, []);
});

// --- Le mode sombre : un choix du visiteur ou, sans choix, celui du système.

/** Les déclarations d'un bloc de site.css, à partir de son sélecteur, dans l'ordre. */
function declarations(css, selecteur) {
  const debut = css.indexOf(`${selecteur} {`);
  assert.ok(debut >= 0, `site.css : bloc ${selecteur} absent`);
  const fin = css.indexOf('}', debut);
  return [...css.slice(css.indexOf('{', debut) + 1, fin).matchAll(/([\w-]+):\s*([^;]+);/g)].map((m) => `${m[1]}: ${m[2].trim()}`);
}

test('le mode sombre choisi et celui du système déclarent les mêmes jetons', () => {
  // Deux copies du même bloc : l'une sert le bouton, l'autre le système sans choix gardé.
  // Une valeur corrigée dans une seule donnerait deux sombres, selon le chemin du visiteur.
  const css = readFileSync(join(RACINE, 'actifs', 'site.css'), 'utf8');
  const choisi = declarations(css, '[data-mode="dark"]');
  const systeme = declarations(css, ':root:not([data-mode])');
  assert.ok(choisi.length > 20, 'le bloc sombre a perdu ses jetons');
  assert.deepEqual(systeme, choisi);
  assert.match(css, /@media \(prefers-color-scheme: dark\) \{\s*:root:not\(\[data-mode\]\) \{/,
    'le bloc du système doit vivre sous @media (prefers-color-scheme: dark)');
});

test('chaque page pose son mode avant la feuille de style, sans attendre', () => {
  // Un mode.js différé ou placé après la feuille laisserait passer une image claire
  // avant la sombre : rien ne casse, la page clignote.
  const fautes = [];
  for (const [chemin, html] of pagesHtml) {
    const tete = html.slice(0, html.indexOf('</head>'));
    const script = tete.match(/<script\b[^>]*\bsrc="[^"]*actifs\/mode\.js"[^>]*>/);
    if (!script) { fautes.push(`${chemin} : mode.js absent de <head>`); continue; }
    if (/\s(defer|async)\b/.test(script[0])) fautes.push(`${chemin} : mode.js différé`);
    if (tete.indexOf(script[0]) > tete.search(/<link rel="stylesheet"/)) fautes.push(`${chemin} : mode.js après la feuille`);
  }
  assert.deepEqual(fautes, []);
});

test('la mise en ligne empreinte chaque script, feuille et image de partage que les pages citent', () => {
  // Un actif chargé sans empreinte resterait en cache chez le visiteur après une mise à jour.
  const script = readFileSync(join(RACINE, 'deploy', 'mise-en-ligne.sh'), 'utf8');
  const boucle = script.match(/^for rel in ([^;]+); do$/m);
  assert.ok(boucle, 'mise-en-ligne.sh : la boucle des empreintes est introuvable');
  const empreintes = new Set(boucle[1].trim().split(/\s+/));
  const charges = new Set();
  for (const [, html] of pagesHtml) {
    for (const m of html.matchAll(/(?:src|href|content)="[^"]*actifs\/([\w./-]+\.(?:js|css|jpg))"/g)) charges.add(m[1]);
  }
  assert.deepEqual([...charges].filter((f) => !empreintes.has(f)).sort(), []);
});

// --- La version publiée : ce que la page Télécharger propose, et sous quel nom.

/** Les chemins des archives dans la release, tels que scripts/publier-version.sh les déclare. */
function archivesDeLaPublication() {
  const script = readFileSync(join(RACINE, '..', 'scripts', 'publier-version.sh'), 'utf8');
  const chemins = [...script.matchAll(/^(?:archives=")?capture-craft-\$version-[^|\n]+\|([^|\n]+)\|/gm)].map((m) => m[1]);
  assert.ok(chemins.length >= 3, 'les archives de scripts/publier-version.sh ne se lisent plus');
  return chemins.sort();
}

test('la version du site est une version publiée', () => {
  assert.match(config.version, /^\d+\.\d+\.\d+$/, 'site.json : version vaut X.Y.Z, sans le v');
  // La section d'une version naît de la demande qui la publie : sans elle, le tag n'existe pas,
  // et chaque bouton de téléchargement mènerait à une page introuvable.
  const journal = readFileSync(join(RACINE, '..', 'CHANGELOG.md'), 'utf8');
  assert.ok(journal.includes(`\n## [${config.version}] — `), `CHANGELOG.md n'a pas de section [${config.version}]`);
});

test('la page Télécharger mène aux archives de cette version, sous les noms que la publication leur donne', () => {
  const release = `${config.depot}/-/releases/v${config.version}`;
  const attendus = archivesDeLaPublication().map((c) => `${release}/downloads/${c}`);
  // Archive GitLab du seul dossier d’exemples public, sans les exécutables des jobs privés.
  const exemples = `${config.depot}/-/archive/v${config.version}/capture-craft-v${config.version}.zip?path=essai`;
  const binaires = /\.(dmg|pkg|zip|exe|msi|msix|appimage|deb|rpm|app|tar\.gz|tgz)(?:[?#]|$)/i;
  for (const langue of config.langues) {
    const page = `${cheminDePage(dictionnaires[langue], langue, 'telecharger')}index.html`;
    const archives = liens(fichiers[page]).filter((l) => l.includes('/downloads/')).sort();
    assert.deepEqual(archives, attendus, page);
  }
  // Ailleurs, une release ne se cite que par celle de site.json : jamais une autre, ni « latest ».
  const fautes = [];
  for (const [chemin, html] of pagesHtml) {
    for (const lien of liens(html)) {
      if (lien.includes('/-/releases') && !(lien === release || lien.startsWith(`${release}/`))) fautes.push(`${chemin} → ${lien}`);
      if (binaires.test(lien) && lien !== exemples && !attendus.includes(lien)) fautes.push(`${chemin} → ${lien}`);
    }
  }
  assert.deepEqual(fautes, []);
});

// --- Les données structurées : ce qu'un moteur lit de l'application, sans rien afficher.

/** Les blocs JSON-LD d'une page, lus comme un moteur les lit. */
function structurees(html) {
  return [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]));
}

test('la racine et chaque accueil décrivent l\'application en données structurées', () => {
  // La racine compte autant que les accueils : c'est l'adresse que les moteurs et l'audit lisent.
  const origine = `https://${config.domaine}/`;
  const accueils = config.langues.map((l) => [`${cheminDePage(dictionnaires[l], l, 'accueil')}index.html`, l]);
  for (const [chemin, langue] of [['index.html', config.langueSource], ...accueils]) {
    const blocs = structurees(fichiers[chemin]);
    assert.equal(blocs.length, 1, `${chemin} : un bloc JSON-LD`);
    const [app] = blocs;
    assert.equal(app['@context'], 'https://schema.org', chemin);
    assert.equal(app['@type'], 'SoftwareApplication', chemin);
    assert.equal(app.name, 'Capture-Craft', chemin);
    assert.equal(app.softwareVersion, config.version, chemin);
    assert.equal(app.description, dictionnaires[langue].pages.accueil.description, chemin);
    assert.deepEqual([app.offers.price, app.offers.priceCurrency], ['0', 'EUR'], chemin);
    assert.equal(app.publisher.name, config.editeur, chemin);
    for (const adresse of [app.url, app.downloadUrl, app.image, app.screenshot]) {
      assert.ok(adresse.startsWith(origine), `${chemin} : ${adresse}`);
      assert.ok(existe(cible('index.html', `/${adresse.slice(origine.length)}`)), `${chemin} : ${adresse} n'existe pas`);
    }
  }
});

test('les systèmes des données structurées sont ceux de la page Télécharger', () => {
  // Personne ne voit ce bloc : un système relevé dans les textes y resterait à l'ancien.
  const [app] = structurees(fichiers['index.html']);
  assert.ok(app, 'la racine n\'a pas de données structurées');
  assert.equal(app.operatingSystem, config.systemes.join(', '));
  assert.equal(config.systemes.length, 3);
  for (const langue of config.langues) {
    const page = fichiers[`${cheminDePage(dictionnaires[langue], langue, 'telecharger')}index.html`];
    const cartes = [...page.matchAll(/<article class="systeme [\s\S]*?<\/article>/g)].map((m) => m[0]);
    assert.equal(cartes.length, config.systemes.length, langue);
    cartes.forEach((carte, i) => {
      assert.match(carte, new RegExp(`>${config.systemes[i]}\\b`), `${langue} : ${config.systemes[i]}`);
    });
  }
});

test('aucun tiret cadratin dans le texte visible', () => {
  const fautes = [];
  for (const langue of config.langues) {
    const plats = clesAPlat(dictionnaires[langue]);
    for (const cle of plats) {
      const valeur = cle.split('.').reduce((o, c) => o[c], dictionnaires[langue]);
      if (valeur.includes('—')) fautes.push(`${langue} : ${cle}`);
    }
  }
  for (const [chemin, html] of pagesHtml) {
    const visible = html.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, '');
    if (visible.includes('—')) fautes.push(chemin);
  }
  assert.deepEqual(fautes, []);
});

test('les icônes du site sont celles de l\'application, sous les mêmes noms', () => {
  const rust = readFileSync(join(RACINE, '..', 'app', 'src', 'icones', 'masques.rs'), 'utf8');
  const app = [...rust.matchAll(/^\s{4}Icone::\w+(?:\(\d\))? => "([\w-]+)",$/gm)].map((m) => m[1]).sort();
  assert.ok(app.length > 40, 'la liste des icônes de l\'application n\'a pas été lue');
  assert.deepEqual(icones(RACINE).noms.sort(), app);
});

test('les barres dessinées et le guide ont les outils de l\'application, dans son ordre', () => {
  // Le site dessine l'application au lieu de la photographier : un outil ajouté ou déplacé n'y
  // change rien de lui-même, et la page montrerait l'ancienne barre sans que rien n'échoue.
  const rust = readFileSync(join(RACINE, '..', 'coeur', 'src', 'profils.rs'), 'utf8');
  const tous = rust.match(/pub const TOUS: \[Outil; (\d+)\] = \[([^\]]+)\]/);
  assert.ok(tous, 'l\'ordre des outils de l\'application ne se lit plus');
  const ordre = [...tous[2].matchAll(/Outil::(\w+)/g)].map((m) => m[1].toLowerCase());
  assert.equal(ordre.length, Number(tous[1]));
  const accueil = readFileSync(join(RACINE, 'gabarits', 'accueil.html'), 'utf8');
  const barres = [...accueil.matchAll(/<span class="barre__outils">([\s\S]*?)<\/span><!-- outils -->/g)];
  assert.equal(barres.length, 2, 'l\'éditeur et l\'annotation sur l\'écran ont chacun leur barre');
  const iconesDe = (texte) => [...texte.matchAll(/\{\{icone ([\w-]+)\}\}/g)].map((m) => m[1]);
  assert.deepEqual(iconesDe(barres[0][1]), ordre, 'la barre de l\'éditeur');
  // Sur l'écran figé, rien à recadrer : on retaille la zone.
  assert.deepEqual(iconesDe(barres[1][1]), ordre.filter((o) => o !== 'rogner'), 'la barre sur l\'écran');
  const guide = readFileSync(join(RACINE, 'gabarits', 'fragments', 'fiches.html'), 'utf8');
  const table = guide.slice(guide.indexOf('id="annoter"'), guide.indexOf('avis--jamais'));
  assert.deepEqual(iconesDe(table), ordre, 'la table du guide');
});

test('les écrans dessinés ont les couleurs de l\'application, sans version claire', () => {
  const rust = readFileSync(join(RACINE, '..', 'app', 'src', 'apparence.rs'), 'utf8');
  const nuit = rust.slice(rust.indexOf('pub const NUIT: Jetons'), rust.indexOf('};', rust.indexOf('pub const NUIT: Jetons')));
  const jetons = Object.fromEntries([...nuit.matchAll(/(\w+): rvb\(0x([0-9a-f]{6})\)/g)].map((m) => [m[1].replaceAll('_', '-'), `#${m[2]}`]));
  assert.ok(Object.keys(jetons).length > 15, 'les jetons de l\'application ne se lisent plus');
  const css = readFileSync(join(RACINE, 'actifs', 'site.css'), 'utf8');
  const duSite = declarations(css, ':root').filter((d) => d.startsWith('--app-')).map((d) => d.slice(6).split(': '));
  const communs = duSite.filter(([nom]) => nom in jetons);
  assert.ok(communs.length > 8, `trop peu de jetons repris de l'application : ${communs.length}`);
  assert.deepEqual(communs.filter(([nom, valeur]) => valeur !== jetons[nom]), []);
  // L'application n'a qu'un thème (ADR 0066) : le mode de la page ne la repeint pas.
  const repeints = ['[data-mode="dark"]', ':root:not([data-mode])'].flatMap((b) => declarations(css, b)).filter((d) => d.startsWith('--app-'));
  assert.deepEqual(repeints, []);
});

test('l\'aperçu local et la mise en ligne envoient la même politique de sécurité', () => {
  const script = readFileSync(join(RACINE, 'deploy', 'mise-en-ligne.sh'), 'utf8');
  const csp = script.match(/Content-Security-Policy "([^"]+)"/);
  assert.ok(csp, 'mise-en-ligne.sh n\'écrit pas de Content-Security-Policy');
  assert.equal(csp[1], ENTETES['Content-Security-Policy']);
});

test('l\'écriture produit un dossier complet, actifs compris', () => {
  const sortie = mkdtempSync(join(tmpdir(), 'site-cc-'));
  try {
    ecrire(sortie, RACINE);
    for (const f of ['fr/index.html', 'actifs/site.css', 'actifs/site.js', 'actifs/mode.js', 'actifs/icones/LICENCE-FLUENT.txt', 'actifs/icones/LICENCE-PHOSPHOR.txt', 'actifs/guide.js', 'actifs/images/littoral.webp', 'actifs/polices/inter-bold.woff2', 'actifs/polices/inter-regular.woff2', 'actifs/polices/jetbrains-mono.woff2']) {
      assert.ok(existsSync(join(sortie, f)), f);
    }
  } finally {
    rmSync(sortie, { recursive: true, force: true });
  }
});

// --- La mise en ligne : la réécriture du bloc Caddy, sur un Caddyfile que d'autres sites partagent.

/** Le passage du script qui réécrit le bloc, extrait tel quel entre ses deux commentaires repères. */
function reecritureCaddy() {
  const script = readFileSync(join(RACINE, 'deploy', 'mise-en-ligne.sh'), 'utf8');
  const debut = script.indexOf('# --- La réécriture du bloc');
  const fin = script.indexOf('# --- Fin de la réécriture ---');
  assert.ok(debut >= 0 && fin > debut, 'les repères de la réécriture manquent dans mise-en-ligne.sh');
  return script.slice(debut, fin);
}

/**
 * Rejoue la réécriture sur `contenu`. Elle lit le Caddyfile en service et écrit une copie de
 * travail ; rend le code de sortie et le Caddyfile qui en résulte : la copie si la réécriture
 * a réussi, le fichier en service sinon.
 */
function reecrire(contenu) {
  const dossier = mkdtempSync(join(tmpdir(), 'cc-caddy-'));
  const fichier = join(dossier, 'Caddyfile');
  const neuf = join(dossier, 'travail-Caddyfile');
  writeFileSync(fichier, contenu);
  const tour = spawnSync('bash', ['-c', `set -euo pipefail; caddyfile="$1"; domaine="$2"; racine="$3"; neuf="$4"\n${reecritureCaddy()}`,
    '_', fichier, config.domaine, '/var/www/capture-craft', neuf], { encoding: 'utf8' });
  // Le fichier en service n'est réécrit qu'après validation de la copie, hors de ce passage :
  // le passage lui-même ne doit jamais y toucher, même quand il réussit.
  assert.equal(readFileSync(fichier, 'utf8'), contenu, 'la réécriture a touché au Caddyfile en service');
  const caddyfile = tour.status === 0 ? readFileSync(neuf, 'utf8') : contenu;
  rmSync(dossier, { recursive: true, force: true });
  return { code: tour.status, caddyfile };
}

const VOISIN = 'portfolio.example.org {\n\troot * /var/www/portfolio/current\n\tfile_server\n}\n';
const SUIVANT = 'jigger.example.org {\n\treverse_proxy 192.0.2.11:80\n}\n';
const unix = { skip: process.platform === 'win32' ? 'bash et awk : la mise en ligne part d\'un poste Unix' : false };

test('la mise en ligne réécrit son bloc sans en ajouter un, ni toucher aux voisins', unix, () => {
  const une = reecrire(VOISIN);
  assert.equal(une.code, 0);
  const deux = reecrire(une.caddyfile + SUIVANT);
  const trois = reecrire(deux.caddyfile);
  assert.equal(trois.caddyfile, deux.caddyfile, 'une publication de plus ne change plus rien');
  const tete = new RegExp(`^${config.domaine.replaceAll('.', '\\.')} \\{$`, 'gm');
  assert.equal(trois.caddyfile.match(tete)?.length, 1);
  assert.ok(trois.caddyfile.includes(VOISIN) && trois.caddyfile.includes(SUIVANT), 'les sites voisins restent');
  assert.ok(trois.caddyfile.includes(`Content-Security-Policy "${ENTETES['Content-Security-Policy']}"`));
  assert.match(trois.caddyfile, /rewrite \* \/404\.html/);
  assert.match(trois.caddyfile, /^\timport \/etc\/caddy\/partages\/referencement-\*\.caddy$/m, 'sans cette ligne, les visites du site ne sont plus comptées');
});

test('un repère de fin abîmé arrête la mise en ligne au lieu d\'effacer les sites qui suivent', unix, () => {
  const publie = reecrire(VOISIN).caddyfile + SUIVANT;
  const abime = publie.replace(`# <<< ${config.domaine}\n`, `# <<< ${config.domaine} \n`);
  assert.notEqual(abime, publie);
  const tour = reecrire(abime);
  assert.notEqual(tour.code, 0);
  assert.equal(tour.caddyfile, abime, 'le Caddyfile reste tel qu\'il était');
});

test('un bloc en double arrête la mise en ligne', unix, () => {
  const bloc = reecrire('').caddyfile;
  const tour = reecrire(bloc + VOISIN + bloc);
  assert.notEqual(tour.code, 0);
  assert.equal(tour.caddyfile, bloc + VOISIN + bloc);
});

// --- La clé que la mise en ligne présente au proxy (#314).

/**
 * Joue mise-en-ligne.sh en entier sur une copie de site/, avec de faux ssh, scp, curl, dig et
 * git : rien ne sort du poste. `reglages` complète deploy.env ; `cle` est une clé qui existe.
 * Rend le code de sortie, les messages, et les arguments de chaque appel à scp et à ssh.
 */
function mettreEnLigne(reglages) {
  const dossier = mkdtempSync(join(tmpdir(), 'cc-cle-'));
  try {
    const outils = join(dossier, 'outils');
    const cle = join(dossier, 'une clé');
    const appels = join(dossier, 'appels');
    cpSync(RACINE, join(dossier, 'site'), {
      recursive: true, filter: (source) => ![join(RACINE, 'dist'), join(RACINE, 'deploy', 'deploy.env')].includes(source),
    });
    mkdirSync(outils);
    writeFileSync(cle, '');
    writeFileSync(appels, '');
    writeFileSync(join(dossier, 'site', 'deploy', 'deploy.env'), `SITE_HOST=root@proxy.invalid\n${reglages(cle)}\n`);
    const note = `printf '%s\\n' "\${0##*/}" "$@" --- >>"${appels}"`;
    const faux = {
      scp: note,
      ssh: `${note}\ncat >/dev/null`,
      git: ':',
      dig: 'echo 192.0.2.10',
      curl: 'while [ $# -gt 0 ]; do [ "$1" = --dump-header ] && echo "content-security-policy: x" >"$2"; shift; done',
      // Les contrôles du site sont ce fichier même : le script les relancerait sans fin.
      node: `[ "$1" = --test ] && exit 0\nexec "${process.execPath}" "$@"`,
    };
    for (const [nom, corps] of Object.entries(faux)) writeFileSync(join(outils, nom), `#!/usr/bin/env bash\n${corps}\n`, { mode: 0o755 });
    const { NODE, SITE_SSH_KEY, ...env } = process.env;
    const tour = spawnSync('bash', [join(dossier, 'site', 'deploy', 'mise-en-ligne.sh')],
      { encoding: 'utf8', env: { ...env, PATH: `${outils}:${env.PATH}` } });
    return { code: tour.status, messages: tour.stdout + tour.stderr, cle,
      appels: readFileSync(appels, 'utf8').split('---\n').filter(Boolean).map((a) => a.trimEnd().split('\n')) };
  } finally {
    rmSync(dossier, { recursive: true, force: true });
  }
}

test('SITE_SSH_KEY nomme la seule clé que la mise en ligne présente, à scp comme à ssh', unix, () => {
  const { code, messages, cle, appels } = mettreEnLigne((c) => `SITE_SSH_KEY="${c}"`);
  assert.equal(code, 0, messages);
  assert.deepEqual(appels.map(([outil]) => outil), ['scp', 'ssh']);
  for (const appel of appels) {
    assert.equal(appel[appel.indexOf('-i') + 1], cle, appel.join(' '));
    // Sans IdentitiesOnly, un agent chargé proposerait d'abord ses propres clés.
    assert.ok(appel.includes('IdentitiesOnly=yes'), appel.join(' '));
  }
});

test('sans SITE_SSH_KEY, ssh choisit ses clés comme avant', unix, () => {
  for (const reglage of ['', 'SITE_SSH_KEY=']) {
    const { code, messages, appels } = mettreEnLigne(() => reglage);
    assert.equal(code, 0, messages);
    assert.equal(appels.length, 2);
    for (const appel of appels) assert.ok(!appel.includes('-i') && !appel.includes('IdentitiesOnly=yes'), appel.join(' '));
  }
});

test('une clé introuvable arrête la mise en ligne avant tout envoi, et le message la nomme', unix, () => {
  const { code, messages, cle, appels } = mettreEnLigne((c) => `SITE_SSH_KEY="${c}-absente"`);
  assert.notEqual(code, 0);
  assert.ok(messages.includes(`${cle}-absente`), messages);
  assert.deepEqual(appels, []);
});

const plan = JSON.parse(readFileSync(join(RACINE, 'guide', 'plan.json'), 'utf8'));
const fiches = plan.flatMap(g => g.fiches);

test('les ateliers 90 à 239, 243 à 302, 307 et 317 sont tous rattachés au guide, une seule fois', () => {
  const issues = fiches.flatMap(f => f.issues ?? []).filter(n => n >= 90);
  // Les tickets 240 à 242 concernent Linux en dehors des ateliers.
  assert.deepEqual(issues.sort((a, b) => a - b), [
    ...Array.from({ length: 150 }, (_, i) => 90 + i),
    ...Array.from({ length: 60 }, (_, i) => 243 + i),
    307, 317
  ]);
  assert.equal(new Set(fiches.map(f => f.id)).size, fiches.length);
  for (const f of fiches) {
    assert.match(f.id, /^[a-z][a-z0-9-]*$/);
    if (f.issues) assert.equal(typeof f.essai, 'boolean', f.id);
    assert.ok(f.voir.length > 0 && !f.voir.includes(f.id), f.id);
  }
});

test('mêmes fiches, mêmes renvois et même repère de version dans toutes les langues', () => {
  const lire = l => JSON.parse(readFileSync(join(RACINE, 'guide', l + '.json'), 'utf8'));
  const original = clesAPlat(lire(config.langueSource)).sort();
  for (const langue of config.langues) {
    const d = dictionnaires[langue];
    const textes = lire(langue);
    assert.deepEqual(clesAPlat(textes).sort(), original, langue);
    assert.deepEqual(Object.keys(textes.rubriques).sort(), plan.map(g => g.id).sort());
    assert.deepEqual(Object.keys(textes.fiches).sort(), fiches.filter(f => !d.guide[f.id]).map(f => f.id).sort());
    const html = fichiers[cheminDePage(d, langue, 'guide') + 'index.html'];
    const sommaire = html.split('<div id="plan">')[1].split('</nav>')[0];
    const articles = [...html.matchAll(/<article id="([^"]+)"[^>]+data-version="(\w+)"[^>]*>([\s\S]*?)<\/article>/g)];
    assert.deepEqual(articles.map(a => a[1]), fiches.map(f => f.id));
    const liens = [...sommaire.matchAll(/<a href="#([^"]+)">([\s\S]*?)<\/a>/g)];
    assert.deepEqual(liens.map(l => l[1]), fiches.map(f => f.id));
    const badge = '<span class="essai-badge">' + d.manuel.essai + '</span>';
    for (const [i, f] of fiches.entries()) {
      const [, id, version, corps] = articles[i];
      const exemples = `${config.depot}/-/archive/v${config.version}/capture-craft-v${config.version}.zip?path=essai`;
      assert.equal(corps.includes(`href="${exemples}"`), !!f.exemples, id);
      if (JSON.stringify(textes.fiches[id] ?? {}).includes('essai/')) assert.ok(f.exemples, id);
      assert.equal(version, f.essai ? 'essai' : 'stable', id);
      assert.equal(liens[i][2].includes(badge), !!f.essai, id);
      assert.equal(corps.split('<h2')[0].includes(badge), !!f.essai, id);
      assert.ok(corps.includes(`<h2 id="t-${id}"`), id);
      for (const autre of f.voir) {
        const lien = liens.find(l => l[1] === autre);
        assert.ok(lien && corps.includes(lien[0]), id + ' → ' + autre);
      }
    }
    const accueil = fichiers[cheminDePage(d, langue, 'accueil') + 'index.html'];
    const parcours = accueil.split('<div class="parcours">')[1].split('</div>')[0];
    for (const [, id, contenu] of parcours.matchAll(/<a href="[^"]*#([\w-]+)">([\s\S]*?)<\/a>/g)) {
      assert.equal(contenu.includes(badge), !!fiches.find(f => f.id === id).essai, id);
    }
  }
});

test('les images du cas pratique sont celles du scénario de recette graphique', () => {
  for (const nom of ['reference.png', 'livraison.png', 'correction.png']) {
    assert.deepEqual(readFileSync(join(ACTIFS, 'images', 'exercice', nom)),
      readFileSync(join(RACINE, '..', 'essai', 'recette', nom)));
  }
});
