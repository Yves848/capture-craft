#!/usr/bin/env node
// Construit a-copier.html : l'article et sa publication, prêts à coller dans LinkedIn.
//
//   node docs/article-linkedin/construire.mjs
//
// LinkedIn ne lit pas le Markdown : coller article.md y laisse des `##`, des `**`, et un
// retour à la ligne toutes les quatre-vingt-dix colonnes. La page rend chaque passage entre
// deux images en HTML simple (titres, paragraphes, listes, gras, liens), et un bouton le
// copie en texte riche, que l'éditeur d'articles de LinkedIn reprend. Les images y sont
// incluses, pour que la page s'ouvre seule, téléchargée sur n'importe quel poste.
//
// Aucune dépendance. Le résultat est versionné : le test d'à côté refuse une page qui ne
// suit plus article.md, publication.md ou les images.

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ICI = dirname(fileURLToPath(import.meta.url));
export const SORTIE = join(ICI, 'a-copier.html');

const echapper = (s) =>
  s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** Le Markdown en ligne de l'article : code, liens, gras. Le code devient du texte simple,
 *  LinkedIn n'ayant pas de code en ligne. */
export function enLigne(texte) {
  const codes = [];
  let s = texte.replace(/`([^`]+)`/g, (_, c) => `\u0000${codes.push(c) - 1}\u0000`);
  s = echapper(s);
  s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, u) => `<a href="${u}">${t}</a>`);
  s = s.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
  return s.replace(/\u0000(\d+)\u0000/g, (_, i) => echapper(codes[Number(i)]));
}

/** Découpe article.md en titre et en suite de blocs : `texte` (HTML) ou `image`. */
export function lireArticle(md) {
  const lignes = md.replace(/\r\n/g, '\n').split('\n');
  let titre = null;
  const blocs = [];
  let html = [];
  let i = 0;

  const fermerTexte = () => {
    if (html.length) blocs.push({ type: 'texte', html: html.join('\n') });
    html = [];
  };

  while (i < lignes.length) {
    const ligne = lignes[i];
    if (!ligne.trim()) { i++; continue; }

    let m;
    if ((m = /^# (.+)$/.exec(ligne))) {
      if (titre !== null) throw new Error(`article.md : un second titre « # », ligne ${i + 1}`);
      titre = m[1].trim();
      i++;
    } else if ((m = /^## (.+)$/.exec(ligne))) {
      html.push(`<h2>${enLigne(m[1].trim())}</h2>`);
      i++;
    } else if ((m = /^!\[([^\]]*)\]\(([^)\s]+)\)\s*$/.exec(ligne))) {
      fermerTexte();
      blocs.push({ type: 'image', alt: m[1], src: m[2] });
      i++;
    } else if (/^(- |\d+\. )/.test(ligne)) {
      const ordonnee = /^\d+\. /.test(ligne);
      const items = [];
      while (i < lignes.length && lignes[i].trim()) {
        const l = lignes[i];
        if (/^(- |\d+\. )/.test(l)) items.push(l.replace(/^(- |\d+\. )/, ''));
        else if (/^\s+\S/.test(l) && items.length) items[items.length - 1] += ' ' + l.trim();
        else throw new Error(`article.md : ligne ${i + 1} inattendue dans une liste`);
        i++;
      }
      const balise = ordonnee ? 'ol' : 'ul';
      html.push(`<${balise}>\n${items.map((t) => `<li>${enLigne(t)}</li>`).join('\n')}\n</${balise}>`);
    } else if (/^(#{3,}|>|```|\||\s{4})/.test(ligne)) {
      throw new Error(`article.md : forme que la page ne sait pas rendre, ligne ${i + 1} : ${ligne}`);
    } else {
      const morceaux = [];
      while (i < lignes.length && lignes[i].trim() && !/^(#|!\[|- |\d+\. )/.test(lignes[i])) {
        morceaux.push(lignes[i].trim());
        i++;
      }
      html.push(`<p>${enLigne(morceaux.join(' '))}</p>`);
    }
  }
  fermerTexte();
  if (titre === null) throw new Error('article.md : pas de titre « # »');
  return { titre, blocs };
}

/** La publication qui partage l'article : du texte brut, paragraphes séparés d'une ligne
 *  vide. Les accents graves y tombent, une publication n'ayant pas de code. */
export function lirePublication(md) {
  return md
    .replace(/\r\n/g, '\n')
    .trim()
    .split(/\n{2,}/)
    .map((p) => p.split('\n').map((l) => l.trim()).join(' ').replace(/`([^`]+)`/g, '$1'))
    .join('\n\n');
}

const TYPES = { '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.png': 'image/png' };

function enDonnees(src) {
  const type = TYPES[extname(src).toLowerCase()];
  if (!type) throw new Error(`image d'un type inattendu : ${src}`);
  return `data:${type};base64,${readFileSync(join(ICI, src)).toString('base64')}`;
}

export function construire() {
  const { titre, blocs } = lireArticle(readFileSync(join(ICI, 'article.md'), 'utf8'));
  const publication = lirePublication(readFileSync(join(ICI, 'publication.md'), 'utf8'));

  let n = 0;
  const etapes = [];
  const etape = (contenu) => etapes.push(`<li class="etape">\n<span class="numero">${++n}</span>\n${contenu}\n</li>`);

  etape(`<div class="corps">
<h3>Le titre</h3>
<p class="titre" id="titre">${echapper(titre)}</p>
<p class="actions"><button type="button" data-copier-texte="titre">Copier le titre</button></p>
</div>`);

  let passage = 0;
  let image = 0;
  for (const bloc of blocs) {
    if (bloc.type === 'texte') {
      passage++;
      etape(`<div class="corps">
<h3>Le passage ${passage}</h3>
<div class="passage" id="passage-${passage}">
${bloc.html}
</div>
<p class="actions"><button type="button" data-copier-riche="passage-${passage}">Copier le passage ${passage}</button></p>
</div>`);
    } else {
      const fichier = bloc.src.split('/').pop();
      const role = image === 0 && passage === 0 ? 'L’image de couverture' : 'L’image';
      image++;
      etape(`<div class="corps">
<h3>${role} <code>${echapper(fichier)}</code></h3>
<figure><img id="image-${image}" src="${enDonnees(bloc.src)}" alt="${echapper(bloc.alt)}"></figure>
<p class="alt">Texte alternatif : <span id="alt-${image}">${echapper(bloc.alt)}</span></p>
<p class="actions">
<button type="button" data-copier-image="image-${image}">Copier l’image</button>
<a class="bouton" href="#" data-telecharger="image-${image}" download="${echapper(fichier)}">Télécharger l’image</a>
<button type="button" data-copier-texte="alt-${image}">Copier le texte alternatif</button>
</p>
</div>`);
    }
  }

  etape(`<div class="corps">
<h3>Publier, puis partager</h3>
<p>Publier l’article. Puis, dans une nouvelle publication, coller ce texte et y joindre le lien
de l’article.</p>
<pre class="publication" id="publication">${echapper(publication)}</pre>
<p class="actions"><button type="button" data-copier-texte="publication">Copier la publication</button></p>
</div>`);

  return GABARIT.replace('{{titre}}', echapper(titre)).replace('{{etapes}}', etapes.join('\n'));
}

const GABARIT = `<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>À coller dans LinkedIn : {{titre}}</title>
<!-- Construit par docs/article-linkedin/construire.mjs depuis article.md et publication.md.
     Ne pas modifier à la main : relancer la construction. -->
<style>
:root { color-scheme: light dark; --fond: #f6f5f2; --carte: #fff; --texte: #1f1f1d; --doux: #6b6a66;
  --trait: #dddad3; --accent: #0a66c2; --ok: #1d7a3a; }
@media (prefers-color-scheme: dark) {
  :root { --fond: #18181a; --carte: #222226; --texte: #ececea; --doux: #a3a29d; --trait: #38383d;
    --accent: #70b5f9; --ok: #6fcf8a; }
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--fond); color: var(--texte);
  font: 16px/1.55 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 46rem; margin: 0 auto; padding: 2rem 1rem 4rem; }
h1 { font-size: 1.5rem; line-height: 1.25; margin: 0 0 .75rem; }
.intro { color: var(--doux); margin: 0 0 2rem; }
.intro ol { padding-left: 1.25rem; }
ol.etapes { list-style: none; margin: 0; padding: 0; }
.etape { display: grid; grid-template-columns: 2.25rem 1fr; gap: .75rem; margin-bottom: 1.25rem; }
.numero { width: 2rem; height: 2rem; border-radius: 50%; display: grid; place-items: center;
  background: var(--accent); color: var(--carte); font-weight: 600; margin-top: .9rem; }
.corps { background: var(--carte); border: 1px solid var(--trait); border-radius: .6rem; padding: .9rem 1.1rem; min-width: 0; }
.corps > h3 { margin: 0 0 .6rem; font-size: .8rem; letter-spacing: .04em; text-transform: uppercase; color: var(--doux); }
.corps > h3 code { text-transform: none; letter-spacing: 0; font-size: .85rem; }
.titre { font-size: 1.25rem; font-weight: 600; margin: 0; }
.passage h2 { font-size: 1.2rem; margin: 1.2rem 0 .4rem; }
.passage > :first-child { margin-top: 0; }
.passage a { color: var(--accent); }
figure { margin: 0; }
img { display: block; max-width: 100%; height: auto; border-radius: .3rem; border: 1px solid var(--trait); }
.alt { color: var(--doux); font-size: .9rem; margin: .6rem 0 0; }
.publication { white-space: pre-wrap; font: inherit; margin: 0; }
.actions { display: flex; flex-wrap: wrap; gap: .5rem; margin: .9rem 0 0; }
button, .bouton { font: inherit; font-size: .9rem; padding: .4rem .85rem; border-radius: 999px; cursor: pointer;
  border: 1px solid var(--accent); background: transparent; color: var(--accent); text-decoration: none; }
button:first-child { background: var(--accent); color: var(--carte); }
button.fait { border-color: var(--ok); background: var(--ok); color: var(--carte); }
button.rate { border-color: #c0392b; background: #c0392b; color: #fff; }
</style>
</head>
<body>
<main>
<h1>L’article LinkedIn, à coller</h1>
<div class="intro">
<p>Sur LinkedIn, <em>Écrire un article</em>, puis suivre les étapes dans l’ordre&nbsp;:</p>
<ol>
<li>chaque passage se copie d’un bouton et se colle tel quel&nbsp;: titres, gras, listes et liens suivent&nbsp;;</li>
<li>chaque image se dépose à sa place, après le passage qui la précède, par le bouton image de LinkedIn,
ou en la collant&nbsp;; son texte alternatif se copie à part.</li>
</ol>
</div>
<ol class="etapes">
{{etapes}}
</ol>
</main>
<script>
(() => {
  const signaler = (bouton, reussi) => {
    const texte = bouton.dataset.texte ??= bouton.textContent;
    bouton.classList.remove('fait', 'rate');
    bouton.classList.add(reussi ? 'fait' : 'rate');
    bouton.textContent = reussi ? 'Copié' : 'Échec de la copie';
    setTimeout(() => { bouton.classList.remove('fait', 'rate'); bouton.textContent = texte; }, 1800);
  };

  // Hors d'un contexte sûr (une page servie en http sur le réseau local), l'API du
  // presse-papiers n'existe pas : l'événement copy reste, et pose les mêmes formats.
  const parEvenement = (formats) => {
    const surCopie = (e) => {
      for (const [type, valeur] of Object.entries(formats)) e.clipboardData.setData(type, valeur);
      e.preventDefault();
    };
    document.addEventListener('copy', surCopie, { once: true });
    const ok = document.execCommand('copy');
    document.removeEventListener('copy', surCopie);
    return ok;
  };

  const copier = async (formats) => {
    if (navigator.clipboard && window.ClipboardItem) {
      try {
        const item = {};
        for (const [type, valeur] of Object.entries(formats)) item[type] = new Blob([valeur], { type });
        await navigator.clipboard.write([new ClipboardItem(item)]);
        return true;
      } catch { /* l'événement copy, ci-dessous */ }
    }
    return parEvenement(formats);
  };

  const enPng = (img) => new Promise((resoudre, rejeter) => {
    const toile = document.createElement('canvas');
    toile.width = img.naturalWidth;
    toile.height = img.naturalHeight;
    toile.getContext('2d').drawImage(img, 0, 0);
    toile.toBlob((b) => (b ? resoudre(b) : rejeter(new Error('png'))), 'image/png');
  });

  document.addEventListener('click', async (e) => {
    const b = e.target.closest('button, a[data-telecharger]');
    if (!b) return;
    const d = b.dataset;
    if (d.telecharger) { b.href = document.getElementById(d.telecharger).src; return; }
    let ok = false;
    try {
      if (d.copierRiche) {
        const el = document.getElementById(d.copierRiche);
        ok = await copier({ 'text/html': '<meta charset="utf-8">' + el.innerHTML, 'text/plain': el.innerText });
      } else if (d.copierTexte) {
        ok = await copier({ 'text/plain': document.getElementById(d.copierTexte).textContent });
      } else if (d.copierImage) {
        const img = document.getElementById(d.copierImage);
        await navigator.clipboard.write([new ClipboardItem({ 'image/png': enPng(img) })]);
        ok = true;
      }
    } catch { ok = false; }
    signaler(b, ok);
  });

  if (!(navigator.clipboard && window.ClipboardItem)) {
    for (const b of document.querySelectorAll('[data-copier-image]')) b.hidden = true;
  }
})();
</script>
</body>
</html>
`;

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  writeFileSync(SORTIE, construire());
  console.log(`Écrit : ${SORTIE}`);
}
