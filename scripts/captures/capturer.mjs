#!/usr/bin/env node
// Les captures d'écran de Capture-Craft lui-même : l'éditeur, la bibliothèque, les réglages et, à
// la demande, l'accueil, en français et en anglais. Le mode d'emploi est dans README.md, à côté.
//
//   node scripts/captures/capturer.mjs [--langue fr|en] [--allure macos|windows|linux]
//                                      [--vue editeur|bibliotheque|reglages|accueil]
//                                      [--rubrique 1…10] [--echelle 1|2] [--sortie DOSSIER]
//
// L'application y tourne avec sa capture factice (`--factice`), sur un écran virtuel
// (Xvfb) où xwd lit sa fenêtre.
//
// Rien ne vient de la machine, rien n'y va. La bibliothèque et les réglages écrivent le chemin
// de leurs fichiers dans leur fenêtre : l'application tourne donc dans un bac à sable
// (bubblewrap) où /home ne contient que le dossier d'une personne inventée, gardé sous target/.
// Elle n'y voit ni le vrai dossier personnel, ni le bureau ouvert, ni son bus.
//
// Les pannes silencieuses gardées ici, chacune arrête le script :
//   - une fenêtre lue avant d'être dessinée donne une image unie : on attend deux lectures
//     identiques, et on refuse une image presque sans couleurs ;
//   - un clic à côté laisse une autre fenêtre devant : chaque vue attend la sienne, par son
//     titre, et vérifie sa taille.

import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { setTimeout as attendre } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { LANGUES, configuration, personne, scenes } from './scenes.mjs';

const RACINE = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const TRAVAIL = join(RACINE, 'target', 'captures');
/** Deux pixels par point, pour le site ; `--echelle 1` montre ce que voit un écran ordinaire. */
let ECHELLE = 2;
const DELAI = 30_000;
/** Une fenêtre dessinée, lissage compris, a des centaines de couleurs ; une vide, une ou deux. */
const COULEURS_MIN = 64;

const ACCUEIL = /^Capture-Craft$/;

const EDITEUR = /\.png — Capture-Craft$/;

// Lancée avec un document, l'application ouvre l'éditeur ; sans, l'accueil. `depuis` et `clic`
// disent d'où, et où cliquer, pour ouvrir les autres fenêtres : des boutons d'icône, dont la
// place ne dépend pas de la langue. `taille` est celle que l'application donne à la fenêtre ;
// tout est en points. `calme` : combien de temps, en millisecondes, l'image ne doit plus
// changer. `puis` : où cliquer encore, une fois la fenêtre ouverte. L'éditeur annonce pendant 4 s
// le fichier qu'il ouvre (DUREE_MESSAGE) : il faut attendre davantage pour que le message ne soit
// pas dans l'image. `horsDuSite` : la vue ne se fait que si on la demande.
const VUES = {
  editeur: { titre: EDITEUR, taille: [1280, 820], document: true, calme: 5000 },
  bibliotheque: {
    titre: /^(Bibliothèque|Library) — Capture-Craft$/,
    taille: { macos: [1000, 700], windows: [1080, 720], linux: [1080, 720] },
    document: true,
    depuis: EDITEUR,
    clic: () => [192, 161], // la fenêtre de la bibliothèque, à droite de la recherche du tiroir
    calme: 1000,
  },
  reglages: {
    titre: /^(Paramètres|Settings) — Capture-Craft$/,
    taille: [1060, 700],
    depuis: ACCUEIL,
    // Les réglages, en haut à droite : sous les boutons de la fenêtre, là où ils sont dans la tête.
    clic: ([largeur], allure) => [largeur - 29, allure === 'macos' ? 26 : 40],
    // Le filigrane d'office, la page qui montre son aperçu. Les mises à jour diraient que cette
    // construction est un essai.
    puis: (allure, rubrique = 9) => [120, (allure === 'macos' ? 103 : 75) + 40 * (rubrique - 1)],
    calme: 1000,
  },
  accueil: {
    titre: ACCUEIL,
    // Au moins : il grandit de ce qu'il a à signaler, et il y a toujours quelque chose ici.
    grandit: true,
    taille: { macos: [520, 420], windows: [520, 388], linux: [520, 388] },
    calme: 1000,
    horsDuSite: true,
  },
};

const lancer = (commande, args, options = {}) =>
  execFileSync(commande, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], timeout: DELAI, ...options });

function exiger(outils) {
  const absents = outils.filter((o) => {
    try {
      execFileSync('sh', ['-c', 'command -v "$1"', 'sh', o], { stdio: 'ignore' });
      return false;
    } catch {
      return true;
    }
  });
  if (absents.length) {
    throw new Error(`outils absents : ${absents.join(', ')} (Fedora : bubblewrap, xorg-x11-server-Xvfb, xdotool, xwd, ImageMagick)`);
  }
}

/** Les exécutables, construits depuis ces sources. */
function construire() {
  const sortie = lancer(
    'cargo',
    ['build', '--release', '--locked', '-p', 'ccraft-app', '-p', 'ccraft', '--message-format=json-render-diagnostics'],
    { cwd: RACINE, maxBuffer: 1 << 28, timeout: 0 },
  );
  const executables = sortie
    .split('\n')
    .filter((l) => l.startsWith('{'))
    .map((l) => JSON.parse(l).executable)
    .filter(Boolean);
  const trouver = (nom) => {
    const chemin = executables.find((e) => e.endsWith(`/${nom}`));
    if (!chemin) throw new Error(`cargo n'a pas donné ${nom}`);
    return chemin;
  };
  return { application: trouver('capture-craft'), ccraft: trouver('ccraft') };
}

/** Garnit la bibliothèque comme l'application la range (ADR 0011) ; rend la première capture. */
function garnir(bibliotheque, langue, ccraft, travail) {
  const visibles = scenes(langue).map((scene) => {
    const jour = scene.date.slice(0, 10);
    const mois = scene.date.slice(0, 7);
    const nom = `${jour} ${scene.date.slice(11, 19).replaceAll(':', '.')} ${scene.application}`;
    const originaux = join(bibliotheque, '.originaux', mois);
    mkdirSync(originaux, { recursive: true });
    mkdirSync(join(bibliotheque, mois), { recursive: true });

    const ecrire = (chemin, image, reste) => {
      const octets = readFileSync(image);
      const [largeur, hauteur] = scene.taille;
      writeFileSync(chemin, JSON.stringify({
        format: 'capture-craft/document',
        version: 9,
        origine: {
          fichier: image.slice(image.lastIndexOf('/') + 1),
          sha256: createHash('sha256').update(octets).digest('hex'),
          largeur,
          hauteur,
        },
        ...reste,
      }, null, 2));
    };

    const brouillon = join(travail, 'scene');
    rmSync(brouillon, { recursive: true, force: true });
    mkdirSync(brouillon, { recursive: true });
    const unie = join(brouillon, 'unie.png');
    lancer('magick', ['-size', scene.taille.join('x'), `xc:${scene.couleur}`, `PNG32:${unie}`]);
    ecrire(join(brouillon, 'fond.json'), unie, { annotations: scene.fond });
    const originale = join(originaux, `${nom}.png`);
    lancer(ccraft, ['rendre', join(brouillon, 'fond.json'), '--sortie', originale]);
    // Le texte que macOS et Windows lisent dans l'image (ADR 0048). Sans ce
    // fichier, l'application s'en plaindrait dans l'image.
    const lignes = scene.fond.filter((a) => a.type === 'texte').map((a) => a.texte);
    const empreinte = createHash('sha256').update(readFileSync(originale)).digest('hex');
    writeFileSync(
      join(originaux, `${nom}.txt`),
      `capture-craft/texte 1 sha256=${empreinte}\n${lignes.join('\n')}\n`,
    );

    const { date, application, fenetre, annotations, cadre } = scene;
    const document = join(originaux, `${nom}.json`);
    ecrire(document, originale, {
      provenance: { date, application, fenetre },
      annotations,
      ...(cadre && { cadre }),
    });
    const visible = join(bibliotheque, mois, `${nom}.png`);
    lancer(ccraft, ['rendre', document, '--sortie', visible]);
    return visible;
  });
  return relative(bibliotheque, visibles[0]);
}

/** Un écran virtuel, sous un numéro que Xvfb choisit lui-même parmi les libres. */
async function ecran() {
  const xvfb = spawn('Xvfb', ['-displayfd', '3', '-screen', '0', '2800x1800x24', '-nolisten', 'tcp'], {
    stdio: ['ignore', 'ignore', 'ignore', 'pipe'],
  });
  const numero = await new Promise((oui, non) => {
    let lu = '';
    xvfb.stdio[3].on('data', (d) => {
      lu += d;
      if (lu.includes('\n')) oui(lu.trim());
    });
    xvfb.on('error', non);
    xvfb.on('exit', (code) => non(new Error(`Xvfb s'est arrêté (${code})`)));
  });
  return { display: `:${numero}`, fermer: () => xvfb.kill() };
}

/** Les fenêtres visibles de l'écran virtuel : identifiant, titre et taille. */
function fenetres(env) {
  let liste = '';
  try {
    liste = execFileSync('xdotool', ['search', '--onlyvisible', '--name', '.'], {
      env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: DELAI,
    });
  } catch {
    return []; // xdotool échoue quand il ne trouve rien
  }
  return liste.trim().split('\n').flatMap((id) => {
    try {
      const x = (...args) => execFileSync('xdotool', [...args, id], {
        env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: DELAI,
      });
      const geometrie = x('getwindowgeometry', '--shell');
      const lire = (cle) => Number(geometrie.match(new RegExp(`^${cle}=(-?\\d+)$`, 'm'))[1]);
      return [{ id, titre: x('getwindowname').trim(), x: lire('X'), y: lire('Y'), taille: [lire('WIDTH'), lire('HEIGHT')] }];
    } catch {
      return []; // fermée entre les deux appels
    }
  });
}

async function fenetre(env, titre, processus) {
  const fin = Date.now() + DELAI;
  for (;;) {
    const ouvertes = fenetres(env);
    const trouvee = ouvertes.find((f) => titre.test(f.titre));
    if (trouvee) return trouvee;
    if (processus.exitCode !== null) throw new Error(`l'application s'est arrêtée (${processus.exitCode})`);
    if (Date.now() > fin) {
      throw new Error(`aucune fenêtre ${titre} ; ouvertes : ${ouvertes.map((f) => `« ${f.titre} »`).join(', ') || 'aucune'}`);
    }
    await attendre(200);
  }
}

/** Les pixels d'un vidage xwd, sans son en-tête ni sa palette : xwd y laisse des octets non
 *  initialisés, qui changent à chaque lecture d'une même fenêtre. */
const pixels = (vidage) => vidage.subarray(vidage.readUInt32BE(0) + 12 * vidage.readUInt32BE(76));

/** Écrit l'image de la fenêtre de titre `titre`, une fois qu'elle n'a plus changé pendant
 *  `calme` millisecondes ; rend la fenêtre.
 *
 *  Elle se recherche à chaque lecture : l'application refait la fenêtre de l'accueil en
 *  démarrant. xwd échoue sur une fenêtre disparue ; `import`, d'ImageMagick, attendrait alors
 *  un clic sans fin, l'écran bloqué. */
async function lire(env, titre, processus, calme, sortie) {
  const fin = Date.now() + DELAI;
  let precedente = '';
  let depuis = 0;
  let couleurs = null;
  for (;;) {
    const f = await fenetre(env, titre, processus);
    let image;
    try {
      image = execFileSync('xwd', ['-silent', '-id', f.id], {
        env, stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 1 << 28, timeout: DELAI,
      });
    } catch {
      image = null; // fermée entre-temps
    }
    const empreinte = image && createHash('sha256').update(pixels(image)).digest('hex');
    if (!image || empreinte !== precedente) {
      depuis = Date.now();
    } else if (Date.now() - depuis >= calme) {
      // Sans date dans le fichier : la même fenêtre donne le même PNG.
      lancer('magick', ['xwd:-', '-strip', '-define', 'png:exclude-chunks=date,time', `PNG24:${sortie}`], {
        input: image, stdio: ['pipe', 'pipe', 'inherit'],
      });
      couleurs = Number(lancer('magick', ['identify', '-format', '%k', sortie]));
      if (couleurs >= COULEURS_MIN) return f;
    }
    if (Date.now() > fin) {
      throw new Error(couleurs === null ? `${titre} : la fenêtre ne cesse pas de changer` : `${titre} : la fenêtre reste vide, ${couleurs} couleur(s)`);
    }
    precedente = empreinte;
    await attendre(250);
  }
}

/** Le dossier personnel d'une personne inventée, sa bibliothèque garnie ; rend le chemin de la
 *  première capture, relatif à ce dossier. */
function emmenager(maison, langue, ccraft, travail) {
  const { images } = personne(langue);
  const reglages = join(maison, '.config', 'Capture-Craft');
  mkdirSync(reglages, { recursive: true });
  mkdirSync(join(maison, '.execution'), { mode: 0o700 });
  writeFileSync(join(maison, '.config', 'user-dirs.dirs'), `XDG_PICTURES_DIR="$HOME/${images}"\n`);
  writeFileSync(join(reglages, 'configuration.json'), JSON.stringify(configuration(langue)));
  const bibliotheque = join(images, 'Capture-Craft');
  return join(bibliotheque, garnir(join(maison, bibliotheque), langue, ccraft, travail));
}

async function capturer(vue, { langue, allure, rubrique, sortie, application, travail, modele, premiere, display }) {
  const { titre, document, depuis, clic, puis, calme } = VUES[vue];
  const taille = VUES[vue].taille[allure] ?? VUES[vue].taille;
  // Une copie neuve par vue : ce qu'une fenêtre écrit ne change pas l'image de la suivante.
  const maison = join(travail, 'maison');
  const chez = `/home/${personne(langue).nom}`;
  rmSync(maison, { recursive: true, force: true });
  cpSync(modele, maison, { recursive: true });
  // Une liste fermée : ni WAYLAND_DISPLAY ni le bus de la session, qui mèneraient au vrai bureau.
  const env = { PATH: process.env.PATH, HOME: travail, DISPLAY: display };
  const interieur = {
    PATH: '/usr/bin',
    HOME: chez,
    XDG_RUNTIME_DIR: `${chez}/.execution`,
    DISPLAY: display,
    LC_ALL: { fr: 'fr_BE.UTF-8', en: 'en_GB.UTF-8' }[langue],
    TZ: 'Europe/Brussels',
    WINIT_X11_SCALE_FACTOR: String(ECHELLE),
    CAPTURE_CRAFT_SYSTEME: allure,
  };
  const processus = spawn('bwrap', [
    '--die-with-parent', '--unshare-pid', '--clearenv',
    ...Object.entries(interieur).flatMap(([nom, valeur]) => ['--setenv', nom, valeur]),
    '--ro-bind', '/', '/', '--dev-bind', '/dev', '/dev', '--proc', '/proc',
    '--tmpfs', '/home', '--bind', maison, chez,
    '--tmpfs', '/opt', '--ro-bind', application, '/opt/capture-craft',
    '--chdir', chez,
    '/opt/capture-craft', '--factice', ...(document ? [join(chez, premiere)] : []),
  ], { stdio: ['ignore', 'ignore', 'inherit'] });
  const arret = new Promise((oui) => processus.once('exit', oui));
  const provisoire = join(travail, `${vue}.png`);
  try {
    const x = (...args) => lancer('xdotool', args, { env });
    if (clic) {
      const origine = await lire(env, depuis, processus, 500, join(travail, 'origine.png'));
      const [cx, cy] = clic(origine.taille.map((t) => t / ECHELLE), allure).map((c) => Math.round(c * ECHELLE));
      x('mousemove', String(origine.x + cx), String(origine.y + cy), 'sleep', '0.2', 'click', '1');
    }
    const voulue = await fenetre(env, titre, processus);
    x('windowraise', voulue.id);
    if (puis) {
      const ouverte = await lire(env, titre, processus, 500, provisoire);
      const [px, py] = puis(allure, rubrique).map((c) => Math.round(c * ECHELLE));
      x('mousemove', String(ouverte.x + px), String(ouverte.y + py), 'sleep', '0.2', 'click', '1');
    }
    x('mousemove', '2799', '1799');
    await lire(env, titre, processus, calme, provisoire);
    const lue = lancer('magick', ['identify', '-format', '%w %h', provisoire]).split(' ').map(Number);
    const juste = (t, i) => t === taille[i] * ECHELLE || (i === 1 && VUES[vue].grandit && t > taille[i] * ECHELLE);
    if (!lue.every(juste)) {
      throw new Error(`${vue} : ${lue.join(' × ')} px au lieu de ${taille.map((t) => t * ECHELLE).join(' × ')}`);
    }
  } finally {
    processus.kill();
    await arret;
  }
  mkdirSync(sortie, { recursive: true });
  const fichier = join(sortie, `${vue}${rubrique ? `-${rubrique}` : ''}-${langue}${allure === 'linux' ? '' : `-${allure}`}.png`);
  renameSync(provisoire, fichier);
  console.log(fichier);
}

function choisir(nom, valeur, permises) {
  if (valeur === undefined) return permises;
  if (!permises.includes(valeur)) throw new Error(`--${nom} ${valeur} : attendu ${permises.join(' ou ')}`);
  return [valeur];
}

async function main() {
  const { values } = parseArgs({
    options: {
      langue: { type: 'string' },
      vue: { type: 'string' },
      rubrique: { type: 'string' },
      echelle: { type: 'string', default: '2' },
      allure: { type: 'string', default: 'linux' },
      sortie: { type: 'string', default: join(RACINE, 'site', 'actifs', 'images', 'captures') },
    },
  });
  ECHELLE = Number(choisir('echelle', values.echelle, ['1', '2'])[0]);
  const langues = choisir('langue', values.langue, LANGUES);
  const [allure] = choisir('allure', values.allure, ['macos', 'windows', 'linux']);
  const vues = values.vue === undefined
    ? Object.keys(VUES).filter((v) => !VUES[v].horsDuSite)
    : choisir('vue', values.vue, Object.keys(VUES));
  const rubrique = values.rubrique === undefined ? undefined : Number(values.rubrique);
  if (rubrique !== undefined && !(Number.isInteger(rubrique) && rubrique >= 1 && rubrique <= 10)) {
    throw new Error(`--rubrique ${values.rubrique} : attendu un rang de 1 à 10`);
  }
  if (process.platform !== 'linux') throw new Error('à lancer sous Linux : Xvfb n\'est pas ailleurs');
  exiger(['cargo', 'bwrap', 'Xvfb', 'xdotool', 'xwd', 'magick']);

  const { application, ccraft } = construire();
  // Un dossier par allure : trois allures peuvent se capturer en même temps.
  const chantier = join(TRAVAIL, allure);
  rmSync(chantier, { recursive: true, force: true });
  mkdirSync(chantier, { recursive: true });
  // Les langues de front, chacune sur son écran. Toutes finissent avant qu'un échec ne remonte :
  // sans quoi il laisserait un écran ou une application derrière lui.
  const faites = await Promise.allSettled(langues.map(async (langue) => {
    const travail = join(chantier, langue);
    const modele = join(travail, 'modele');
    const premiere = emmenager(modele, langue, ccraft, travail);
    const { display, fermer } = await ecran();
    try {
      for (const vue of vues) {
        await capturer(vue, { langue, allure, rubrique, sortie: resolve(values.sortie), application, travail, modele, premiere, display });
      }
    } finally {
      fermer();
    }
  }));
  const echecs = faites.filter((f) => f.status === 'rejected').map((f) => f.reason.message);
  if (echecs.length) throw new Error(echecs.join('\ncapturer : '));
}

main().catch((e) => {
  console.error(`capturer : ${e.message}`);
  process.exitCode = 1;
});
