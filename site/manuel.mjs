// Un sommaire et un état de publication communs aux traductions.
// Tout le contenu est disponible en HTML, y compris sans JavaScript.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

function texte(s) {
  if (typeof s !== 'string' || !s.trim()) throw new Error('Texte manquant dans le guide');
  return s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;').replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>');
}

function procedure({ titre, intro, etapes, note }, code) {
  if (etapes.length < 3) throw new Error(`Procédure incomplète : ${titre}`);
  return `<h2>${texte(titre)}</h2>
    <p class="introduction">${texte(intro)}</p>
    <ol class="pas">${etapes.map(e => `<li>${texte(e)}</li>`).join('')}</ol>
    ${code ? `<pre class="code graphite" data-copiable><code>${texte(code)}</code></pre>` : ''}
    <div class="avis">{{icone alerte}}<p>${texte(note)}</p></div>`;
}

function exercice() {
  const fichiers = { reference: '{{t manuel.reference}}', livraison: '{{t manuel.livraison}}', correction: '{{t manuel.correction}}' };
  return `<h3>{{t manuel.exercice}}</h3><div class="exercice">${Object.entries(fichiers).map(([nom, titre]) => {
    const chemin = `{{actif images/exercice/${nom}.png}}`;
    return `<a href="${chemin}" download><img loading="lazy" src="${chemin}" alt="">↓ ${titre}</a>`;
  }).join('')}</div>`;
}

export function composerGuide(racine, { langue, dictionnaire, fragments }) {
  const lire = nom => JSON.parse(readFileSync(join(racine, 'guide', nom + '.json'), 'utf8'));
  const plan = lire('plan');
  const { rubriques, fiches } = lire(langue);
  // Les fiches historiques ont une structure propre (raccourcis, tableaux d’outils…).
  const parties = fragments.fiches.split(/<!-- fiche id="([\w-]+)" -->\s*/);
  const libres = new Map();
  for (let i = 1; i < parties.length; i += 2) libres.set(parties[i], parties[i + 1]);

  const articles = plan.flatMap(g => g.fiches);
  const parId = new Map(articles.map(f => [f.id, f]));
  if (parId.size !== articles.length) throw new Error('Identifiant de fiche en double');
  const badge = f => f.essai ? '<span class="essai-badge">{{t manuel.essai}}</span>' : '';
  const lien = id => {
    const fiche = parId.get(id);
    if (!fiche) throw new Error(`Fiche inconnue : ${id}`);
    const titre = fiches[id]?.titre ?? dictionnaire.guide[id]?.titre;
    return `<a href="#${id}"><span>${texte(titre)}</span>${badge(fiche)}</a>`;
  };
  const sommaire = plan.map(g => `<details>
    <summary>{{icone ${g.icone}}}${texte(rubriques[g.id])}</summary>
    ${g.fiches.map(f => lien(f.id)).join('\n')}
  </details>`).join('\n');
  const contenu = plan.flatMap(g => g.fiches.map(f => {
    const id = f.id;
    const corps = libres.get(id) ?? procedure(fiches[id], f.code);
    const langueImage = f.langueImage ?? langue;
    const precision = langueImage === langue ? '' : ' · {{t manuel.interfaceFr}}';
    const image = f.image ? `{{actif images/captures/${f.image}-${langueImage}.png}}` : '';
    return `<article id="${id}" class="etape-guide" data-version="${f.essai ? 'essai' : 'stable'}" aria-labelledby="t-${id}">
      <div class="rubrique">${texte(rubriques[g.id])} ${badge(f)}</div>
      <div class="explication">${corps.replace('<h2>', `<h2 id="t-${id}" tabindex="-1">`)}</div>
      ${image ? `<a class="illustration" href="${image}"><img loading="lazy" src="${image}" alt="${texte(fiches[id]?.titre ?? dictionnaire.guide[id].titre)}"><span>{{icone loupe}}{{t manuel.agrandir}}${precision}</span></a>` : ''}
      ${f.exemples ? '<p><a class="lien-exemples" href="{{config depot}}/-/archive/v{{config version}}/capture-craft-v{{config version}}.zip?path=essai">{{icone dossier}}{{t manuel.exemples}}</a></p>' : ''}
      ${id === 'recette' ? exercice() : ''}
      <aside class="voir"><h3>{{t manuel.voir}}</h3>${f.voir.map(lien).join('')}</aside>
    </article>`;
  })).join('\n');
  return { sommaire, fiches: contenu, nombre: String(articles.length) };
}
