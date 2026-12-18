# Article LinkedIn — présenter Capture-Craft

[La page à coller](a-copier.html) · [L'article, sa source](article.md) ·
[La publication qui le partage](publication.md) · [Les images](images/)

L'article dit pourquoi Capture-Craft existe, ce qu'il fait à la souris et en ligne de
commande, comment il sert aux agents et à Lineside, où le télécharger, et qu'il se met à jour
seul une fois installé (issue #71).

## Publier

LinkedIn ne lit pas le Markdown : `article.md` collé tel quel y laisse des `##`, des `**` et
un retour à la ligne toutes les quatre-vingt-dix colonnes. On publie donc depuis
[`a-copier.html`](a-copier.html), une page autonome, images comprises.

1. Télécharger `a-copier.html` depuis GitLab (bouton *Télécharger* du fichier), puis l'ouvrir
   dans le navigateur, sur le Mac ou le PC.
2. Sur LinkedIn, *Écrire un article*.
3. Suivre les étapes de la page, dans l'ordre. Le titre se copie à part. Chaque passage se
   copie d'un bouton et se colle tel quel : titres, gras, listes et liens suivent. Chaque
   image se dépose après le passage qui la précède, téléchargée depuis la page puis déposée
   par le bouton image de LinkedIn, ou copiée puis collée. Son texte alternatif se copie à
   part.
4. Publier, puis partager l'article avec la publication, dernière étape de la page.

La page se construit depuis `article.md`, `publication.md` et les images. Après toute
modification de l'un d'eux :

```sh
node /home/yves/git/capture-craft/docs/article-linkedin/construire.mjs
```

`scripts/verifier.sh` refuse une page en retard sur sa source, et un reste de Markdown
dans un passage. La page ne rend que ce que l'article emploie : titres `#` et `##`,
paragraphes, listes, gras, liens, code en ligne (rendu en texte simple, LinkedIn n'ayant pas
de code en ligne) et images seules sur leur ligne. Toute autre forme arrête la construction.

| Image | Où | Ce qu'elle montre |
|---|---|---|
| [`00-couverture.jpg`](images/00-couverture.jpg) | couverture | le titre du site, l'éditeur et `ccraft` |
| [`02-editeur.png`](images/02-editeur.png) | « À la souris » | l'éditeur réel, sur un document annoté |
| [`03-bibliotheque.png`](images/03-bibliotheque.png) | « À la souris » | la fenêtre de la bibliothèque |
| [`04-ligne-de-commande.png`](images/04-ligne-de-commande.png) | « En ligne de commande » | `ccraft` et l'image qu'il rend |
| [`05-verification-des-masques.png`](images/05-verification-des-masques.png) | « Avec des agents » | la vue agrandie où l'agent vérifie ses masques |
| [`06-mises-a-jour.png`](images/06-mises-a-jour.png) | « L'installer » | le réglage des mises à jour |

LinkedIn montre la couverture en 16:9 dans l'article, et la recoupe d'environ 40 pixels en
haut et en bas (1,91:1) dans le fil : rien d'utile n'y est à moins de 75 pixels du bord.
[`01-site.png`](images/01-site.png), l'accueil du site en 16:10, sert de couverture de
rechange.

## Comment les images ont été faites

Rien n'y est réel : le journal est la capture inventée de `essai/capture.png`, l'adresse, le
courriel et le jeton sont fictifs, et les scènes du site sont dessinées.

- **L'éditeur, la bibliothèque, les réglages** : la 0.11.0 construite depuis `main`, sous
  Linux, sur un écran virtuel à l'échelle 2, avec un dossier personnel jetable. La
  bibliothèque porte six images tirées du site et du journal. Les réglages s'arrêtent avant
  la ligne « version d'essai », propre à une version non publiée.
- **La ligne de commande** : les commandes et leurs sorties sont celles de `ccraft` 0.11.0 sur
  ce document ; seul le cadre du terminal est dessiné.
- **La vérification des masques** : `ccraft reperer journal.json --zone 470,130,320,210`,
  agrandi deux fois au pixel près.
- **La couverture** : une page HTML, [`couverture/couverture.html`](couverture/couverture.html),
  aux polices et aux couleurs du site, qui pose l'image de l'éditeur ci-dessus et les vraies
  commande et sortie de `ccraft`. `node docs/article-linkedin/couverture/rendre.mjs` la rend
  en `images/00-couverture.jpg` ; il demande `puppeteer-core` installé en global et Chromium.
- **L'accueil du site** (`01-site.png`) : la page servie par `node site/servir.mjs`.

## La publication qui partage l'article

Son texte est dans [`publication.md`](publication.md). La dernière étape de la page la copie
en texte brut, sans les accents graves du code.
