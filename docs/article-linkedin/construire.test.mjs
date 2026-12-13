// Les contrôles de a-copier.html, la page d'où l'article se colle dans LinkedIn.
//   node --test docs/article-linkedin/
// Ce qui casserait sans bruit : une page qui ne suit plus article.md (on publierait
// l'ancien texte), et un reste de Markdown qui finirait tel quel dans l'article publié.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { SORTIE, construire, lireArticle, lirePublication } from './construire.mjs';

const ICI = dirname(fileURLToPath(import.meta.url));
const article = readFileSync(join(ICI, 'article.md'), 'utf8');

test('a-copier.html suit article.md, publication.md et les images', () => {
  assert.ok(
    readFileSync(SORTIE, 'utf8') === construire(),
    'a-copier.html est en retard : node docs/article-linkedin/construire.mjs',
  );
});

test('aucun passage ne garde de Markdown ni de retour à la ligne de la source', () => {
  const { blocs } = lireArticle(article);
  for (const { html } of blocs.filter((b) => b.type === 'texte')) {
    for (const reste of ['**', '`', '](', '![', '\n#', '\n- ']) {
      assert.ok(!html.includes(reste), `reste de Markdown « ${reste} » dans : ${html.slice(0, 120)}`);
    }
    for (const [, contenu] of html.matchAll(/<(?:p|li)>([\s\S]*?)<\/(?:p|li)>/g)) {
      assert.ok(!contenu.includes('\n'), `retour à la ligne dans un paragraphe : ${contenu.slice(0, 120)}`);
    }
  }
});

test('chaque image de article.md a sa place, dans l’ordre', () => {
  const attendues = [...article.matchAll(/^!\[[^\]]*\]\(([^)]+)\)/gm)].map((m) => m[1]);
  const { blocs } = lireArticle(article);
  assert.deepEqual(blocs.filter((b) => b.type === 'image').map((b) => b.src), attendues);
  assert.ok(attendues.length > 0);
});

test('la publication est du texte brut, un paragraphe par ligne', () => {
  const p = lirePublication(readFileSync(join(ICI, 'publication.md'), 'utf8'));
  assert.ok(!p.includes('`'));
  for (const paragraphe of p.split('\n\n')) assert.ok(!paragraphe.includes('\n'));
});

test('une forme que la page ne rend pas arrête la construction', () => {
  assert.throws(() => lireArticle('# T\n\n> une citation\n'), /ne sait pas rendre/);
  assert.throws(() => lireArticle('## Sans titre\n'), /pas de titre/);
});
