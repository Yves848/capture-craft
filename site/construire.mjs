#!/usr/bin/env node
// Construit le site de Capture-Craft dans site/dist/ : une copie par langue, depuis les
// mêmes gabarits et un dictionnaire par langue (ADR 0016).
//
//   node site/construire.mjs              # écrit site/dist/
//   node site/construire.mjs --sortie D   # ailleurs
//
// Aucune dépendance : Node seul. Ce qui casserait en silence casse ici, à la construction :
// une clé absente d'un dictionnaire, un lien vers une page inconnue, un gabarit qui nomme
// une configuration qui n'existe pas. Rien n'est écrit tant que tout n'a pas été résolu.

import { readFileSync, writeFileSync, mkdirSync, rmSync, cpSync, existsSync, readdirSync } from 'node:fs';
import { dirname, join, relative, posix } from 'node:path';
import { fileURLToPath } from 'node:url';

import { composerGuide } from './manuel.mjs';

const ICI = dirname(fileURLToPath(import.meta.url));

/** Les icônes de l'application, sous leurs noms : scripts/icones/au-trait.py écrit icones.json
 *  en même temps que les siennes. Une page les porte dans son HTML, sans script. */
export function icones(racine = ICI) {
  const dessins = JSON.parse(readFileSync(join(racine, 'icones.json'), 'utf8'));
  return {
    noms: Object.keys(dessins),
    svg: (nom, classes) => `<svg class="${['icone', classes].filter(Boolean).join(' ')}" viewBox="0 0 20 20" ` +
      `fill="currentColor" aria-hidden="true" focusable="false">${dessins[nom]}</svg>`,
  };
}

export function lireConfiguration(racine = ICI) {
  const config = JSON.parse(readFileSync(join(racine, 'site.json'), 'utf8'));
  const dictionnaires = {};
  for (const langue of config.langues) {
    dictionnaires[langue] = JSON.parse(readFileSync(join(racine, 'langues', `${langue}.json`), 'utf8'));
  }
  return { config, dictionnaires };
}

/** Les clés d'un dictionnaire, à plat : `accueil.titre`, `guide.etapes.1.titre`… */
export function clesAPlat(objet, prefixe = '') {
  const cles = [];
  for (const [cle, valeur] of Object.entries(objet)) {
    const chemin = prefixe ? `${prefixe}.${cle}` : cle;
    if (valeur !== null && typeof valeur === 'object') cles.push(...clesAPlat(valeur, chemin));
    else cles.push(chemin);
  }
  return cles;
}

function valeurA(objet, chemin) {
  return chemin.split('.').reduce((o, c) => (o == null ? undefined : o[c]), objet);
}

/** Le chemin d'une page dans une langue, depuis la racine du site : `fr/`, `en/download/`. */
export function cheminDePage(dictionnaire, langue, page) {
  const segment = valeurA(dictionnaire, `pages.${page}.chemin`);
  if (segment === undefined) throw new Error(`${langue} : pages.${page}.chemin manque`);
  return segment === '' ? `${langue}/` : `${langue}/${segment}/`;
}

/** Un lien relatif d'une page vers une autre ; `depuis` et `vers` sont des chemins de racine. */
function relatif(depuis, vers) {
  const [cible, ancre] = vers.split('#');
  const dossier = depuis.endsWith('/') ? depuis : posix.dirname(depuis) + '/';
  let r = posix.relative(dossier, cible || dossier);
  if (cible.endsWith('/') && r !== '') r += '/';
  if (r === '') r = './';
  return ancre ? `${r}#${ancre}` : r;
}

const ECHAPPER = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const echapper = (texte) => String(texte).replace(/[&<>"']/g, (c) => ECHAPPER[c]);

/**
 * Rend un gabarit. La syntaxe tient en huit formes, toutes entre doubles accolades :
 *   {{t cle}}           le texte de la clé, dans la langue de la page (HTML permis)
 *   {{lien page#ancre}} un lien relatif vers une page du site, dans la même langue
 *   {{actif chemin}}    un lien relatif vers un fichier de site/actifs/
 *                       (absolus, `/fr/…`, dans la page d'erreur : elle est servie partout)
 *   {{config cle}}      une valeur de site.json, échappée
 *   {{#si cle}}…{{sinon}}…{{/si}}   selon une valeur de site.json, nulle ou non
 *   {{inclure nom}}     un fragment de site/gabarits/fragments/
 *   {{icone nom}}       une icône de l'application (icones.json)
 *   {{var nom}}         une valeur calculée par la construction (titre, contenu…)
 * Une forme inconnue, une clé absente : la construction s'arrête et dit où.
 */
export function rendre(gabarit, contexte, ou = 'gabarit') {
  const { dictionnaire, langue, config, fragments, variables = {} } = contexte;
  const chemin = contexte.chemin;
  let texte = gabarit;

  // Les conditions d'abord : leur contenu peut porter toutes les autres formes.
  texte = texte.replace(/\{\{#si ([\w.]+)\}\}([\s\S]*?)(?:\{\{sinon\}\}([\s\S]*?))?\{\{\/si\}\}/g,
    (_, cle, alors, sinon = '') => {
      const v = valeurA(config, cle);
      if (v === undefined) throw new Error(`${ou} : {{#si ${cle}}}, clé absente de site.json`);
      return v ? alors : sinon;
    });

  // Les fragments, rendus à leur tour.
  texte = texte.replace(/\{\{inclure ([\w-]+)\}\}/g, (_, nom) => {
    if (!(nom in fragments)) throw new Error(`${ou} : fragment inconnu « ${nom} »`);
    return rendre(fragments[nom], contexte, `fragment ${nom}`);
  });

  // Une valeur de dictionnaire peut elle-même porter des liens ; on repasse donc jusqu'à
  // ce qu'il n'en reste plus, avec une limite qui arrête une clé qui se citerait.
  for (let passe = 0; passe < 4 && texte.includes('{{'); passe++) {
    texte = texte.replace(/\{\{(\w+)(?: ([^}]*))?\}\}/g, (forme, verbe, arg = '') => {
      arg = arg.trim();
      switch (verbe) {
        case 't': {
          const v = valeurA(dictionnaire, arg);
          if (typeof v !== 'string') throw new Error(`${ou} : {{t ${arg}}} absent du dictionnaire ${langue}`);
          return v;
        }
        case 'lien': {
          const [page, ancre] = arg.split('#');
          if (!config.pages.includes(page)) throw new Error(`${ou} : {{lien ${arg}}}, page inconnue`);
          const vers = cheminDePage(dictionnaire, langue, page) + (ancre ? `#${ancre}` : '');
          return contexte.absolu ? `/${vers}` : relatif(chemin, vers);
        }
        case 'actif':
          return contexte.absolu ? `/actifs/${arg}` : relatif(chemin, `actifs/${arg}`);
        case 'config': {
          const v = valeurA(config, arg);
          if (v === undefined || v === null || typeof v === 'object') {
            throw new Error(`${ou} : {{config ${arg}}} absent ou non affichable`);
          }
          return echapper(v);
        }
        case 'icone': {
          const [nom, ...classes] = arg.split(/\s+/);
          if (!contexte.icones.noms.includes(nom)) throw new Error(`${ou} : {{icone ${nom}}}, icône inconnue`);
          return contexte.icones.svg(nom, classes.join(' '));
        }
        case 'var': {
          if (!(arg in variables)) throw new Error(`${ou} : {{var ${arg}}} inconnue`);
          return variables[arg];
        }
        default:
          throw new Error(`${ou} : forme inconnue ${forme}`);
      }
    });
  }
  if (texte.includes('{{')) throw new Error(`${ou} : une forme {{…}} reste après quatre passes`);
  return texte;
}

function lireFragments(racine) {
  const dossier = join(racine, 'gabarits', 'fragments');
  const fragments = {};
  for (const nom of readdirSync(dossier)) {
    if (nom.endsWith('.html')) fragments[nom.slice(0, -5)] = readFileSync(join(dossier, nom), 'utf8');
  }
  return fragments;
}

/** Les liens vers la même page dans les autres langues, et le sélecteur de langue. */
function alternatives(config, dictionnaires, page, chemin) {
  const liens = [];
  const choix = [];
  for (const langue of config.langues) {
    const d = dictionnaires[langue];
    const vers = cheminDePage(d, langue, page);
    liens.push(`<link rel="alternate" hreflang="${langue}" href="https://${config.domaine}/${vers}">`);
    const courant = vers === chemin;
    choix.push(`<a class="langues__a" href="${relatif(chemin, vers)}" hreflang="${langue}" lang="${langue}"` +
      (courant ? ' aria-current="true"' : '') + ` data-langue="${langue}">${echapper(d.langue.code)}</a>`);
  }
  const source = cheminDePage(dictionnaires[config.langueSource], config.langueSource, page);
  liens.push(`<link rel="alternate" hreflang="x-default" href="https://${config.domaine}/${source}">`);
  return { alternatives: liens.join('\n    '), langues: choix.join('') };
}

/**
 * L'application décrite aux moteurs (schema.org/SoftwareApplication), en JSON-LD. Rien n'y est
 * écrit à la main que la page ne dise déjà : version et systèmes viennent de site.json, le texte
 * du dictionnaire. Aucune note ni avis : il n'y en a pas, et en inventer ferait écarter le site.
 */
function donneesStructurees(config, dictionnaire, langue) {
  const adresse = (chemin) => `https://${config.domaine}/${chemin}`;
  const editeur = { '@type': 'Organization', name: config.editeur };
  const application = {
    '@context': 'https://schema.org',
    '@type': 'SoftwareApplication',
    '@id': adresse('#application'),
    name: 'Capture-Craft',
    description: valeurA(dictionnaire, 'pages.accueil.description'),
    url: adresse(cheminDePage(dictionnaire, langue, 'accueil')),
    applicationCategory: 'UtilitiesApplication',
    operatingSystem: config.systemes.join(', '),
    softwareVersion: config.version,
    downloadUrl: adresse(cheminDePage(dictionnaire, langue, 'telecharger')),
    image: adresse('actifs/images/icone-512.png'),
    screenshot: adresse(`actifs/images/captures/editeur-${langue}.png`),
    inLanguage: config.langues,
    license: ['https://opensource.org/license/mit', 'https://www.apache.org/licenses/LICENSE-2.0'],
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' },
    author: editeur,
    publisher: editeur,
  };
  // « < » échappé : un texte qui porterait « </script> » fermerait le bloc avant sa fin.
  return `<script type="application/ld+json">${JSON.stringify(application).replaceAll('<', '\\u003c')}</script>`;
}

/** Construit tout le site en mémoire : { 'fr/index.html': '…', … }. */
export function construire(racine = ICI) {
  const { config, dictionnaires } = lireConfiguration(racine);
  const fragments = lireFragments(racine);
  const lesIcones = icones(racine);
  const squelette = readFileSync(join(racine, 'gabarits', 'page.html'), 'utf8');
  const fichiers = {};

  for (const langue of config.langues) {
    const dictionnaire = dictionnaires[langue];
    for (const page of config.pages) {
      const chemin = cheminDePage(dictionnaire, langue, page);
      const corps = readFileSync(join(racine, 'gabarits', `${page}.html`), 'utf8');
      const contexte = { dictionnaire, langue, chemin, config, fragments, icones: lesIcones };
      if (page === 'guide') contexte.variables = composerGuide(racine, contexte);
      const { alternatives: alt, langues } = alternatives(config, dictionnaires, page, chemin);
      const titre = valeurA(dictionnaire, `pages.${page}.titre`);
      const description = valeurA(dictionnaire, `pages.${page}.description`);
      if (typeof titre !== 'string' || typeof description !== 'string') {
        throw new Error(`${langue} : pages.${page}.titre ou .description manque`);
      }
      contexte.variables = {
        page,
        titre: echapper(titre),
        description: echapper(description),
        alternatives: alt,
        langues,
        structurees: page === 'accueil' ? donneesStructurees(config, dictionnaire, langue) : '',
        canonique: `https://${config.domaine}/${chemin}`,
        contenu: rendre(corps, contexte, `${langue}/${page}.html`),
      };
      // Le lien de la page courante, dans l'entête, le dit aux lecteurs d'écran.
      fichiers[`${chemin}index.html`] = rendre(squelette, contexte, `${langue}/page.html (${page})`)
        .replaceAll(`data-page-lien="${page}"`, `data-page-lien="${page}" aria-current="page"`);
    }
  }

  // La racine choisit la langue ; la page d'erreur parle les deux, en adresses absolues,
  // puisqu'elle est servie à n'importe quelle adresse.
  for (const [nom, chemin] of [['racine', 'index.html'], ['404', '404.html']]) {
    const gabarit = readFileSync(join(racine, 'gabarits', `${nom}.html`), 'utf8');
    const contexte = {
      dictionnaire: dictionnaires[config.langueSource], langue: config.langueSource, chemin, config, fragments,
      icones: lesIcones,
      absolu: nom === '404',
      variables: {
        ...Object.fromEntries(config.langues.map((l) => [`accueil-${l}`, cheminDePage(dictionnaires[l], l, 'accueil')])),
        // L'aperçu d'un lien partagé vers la racine : celui de l'accueil, dans la langue source.
        titre: echapper(dictionnaires[config.langueSource].pages.accueil.titre),
        description: echapper(dictionnaires[config.langueSource].pages.accueil.description),
        canonique: `https://${config.domaine}/`,
        structurees: donneesStructurees(config, dictionnaires[config.langueSource], config.langueSource),
      },
    };
    fichiers[chemin] = rendre(gabarit, contexte, `${nom}.html`);
  }

  fichiers['sitemap.xml'] = planDuSite(config, dictionnaires);
  fichiers['robots.txt'] = `User-agent: *\nAllow: /\nSitemap: https://${config.domaine}/sitemap.xml\n`;
  return { config, dictionnaires, fichiers };
}

function planDuSite(config, dictionnaires) {
  const entrees = [];
  for (const page of config.pages) {
    for (const langue of config.langues) {
      const loc = `https://${config.domaine}/${cheminDePage(dictionnaires[langue], langue, page)}`;
      const alt = config.langues.map((l) =>
        `    <xhtml:link rel="alternate" hreflang="${l}" href="https://${config.domaine}/${cheminDePage(dictionnaires[l], l, page)}"/>`);
      entrees.push(`  <url>\n    <loc>${loc}</loc>\n${alt.join('\n')}\n  </url>`);
    }
  }
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${entrees.join('\n')}\n</urlset>\n`;
}

/** Écrit le site construit dans `sortie`, actifs compris. */
export function ecrire(sortie, racine = ICI) {
  const { fichiers } = construire(racine);
  rmSync(sortie, { recursive: true, force: true });
  for (const [chemin, contenu] of Object.entries(fichiers)) {
    const cible = join(sortie, chemin);
    mkdirSync(dirname(cible), { recursive: true });
    writeFileSync(cible, contenu);
  }
  cpSync(join(racine, 'actifs'), join(sortie, 'actifs'), { recursive: true });
  return Object.keys(fichiers).length;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const i = process.argv.indexOf('--sortie');
  const sortie = i > 0 ? process.argv[i + 1] : join(ICI, 'dist');
  try {
    const n = ecrire(sortie);
    console.log(`Site construit : ${n} pages dans ${relative(process.cwd(), sortie) || '.'}`);
  } catch (erreur) {
    console.error(`Construction refusée : ${erreur.message}`);
    process.exit(1);
  }
}

export { relatif, echapper, existsSync };
