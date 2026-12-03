# Article LinkedIn — présenter Capture-Craft

[L'article, prêt à coller](article.md) · [Les images](images/)

L'article dit pourquoi Capture-Craft existe, ce qu'il fait à la souris et en ligne de
commande, comment il sert aux agents et à Lineside, où le télécharger, et qu'il se met à jour
seul une fois installé (issue #71).

## Publier

1. Sur LinkedIn, *Écrire un article*.
2. **Image de couverture** : [`00-couverture.jpg`](images/00-couverture.jpg), 1920 × 1080.
3. **Titre** : la première ligne de [`article.md`](article.md), sans le `#`.
4. Le corps, section par section : les titres `##` en *Titre*, les listes en listes. Chaque
   image se dépose à sa place, et son texte alternatif est celui entre crochets dans
   `article.md`.
5. Publier, puis partager l'article avec la publication plus bas.

| Image | Où | Ce qu'elle montre |
|---|---|---|
| [`00-couverture.jpg`](images/00-couverture.jpg) | couverture | l'accueil du site |
| [`02-editeur.png`](images/02-editeur.png) | « À la souris » | l'éditeur réel, sur un document annoté |
| [`03-bibliotheque.png`](images/03-bibliotheque.png) | « À la souris » | la fenêtre de la bibliothèque |
| [`04-ligne-de-commande.png`](images/04-ligne-de-commande.png) | « En ligne de commande » | `ccraft` et l'image qu'il rend |
| [`05-verification-des-masques.png`](images/05-verification-des-masques.png) | « Avec des agents » | la vue agrandie où l'agent vérifie ses masques |
| [`06-mises-a-jour.png`](images/06-mises-a-jour.png) | « L'installer » | le réglage des mises à jour |

[`01-site.png`](images/01-site.png) est la même vue d'accueil, entière et en 16:10, si
LinkedIn recadre mal la couverture.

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
- **La couverture** : la page d'accueil du site, servie par `node site/servir.mjs`.

## La publication qui partage l'article

> J'alterne entre un Mac et un PC, et j'en avais assez de capturer l'écran de deux façons
> différentes : deux outils, deux dossiers, des annotations qu'on ne reprend pas d'un côté
> à l'autre.
>
> Alors j'ai écrit Capture-Craft : le même outil de capture d'écran sous macOS et sous
> Windows. On fige l'écran, on trace une zone, on annote, et la capture est rangée dans un
> dossier chez soi. Pas de compte, pas de nuage, pas d'abonnement.
>
> Il a aussi une ligne de commande, `ccraft`, et un skill qui apprend à Claude Code à
> annoter une capture et à en masquer les secrets. Mes agents s'en servent dans Lineside pour
> illustrer leurs tickets.
>
> Une fois installé, il se met à jour tout seul.
>
> L'article raconte pourquoi et comment, captures à l'appui 👇
>
> #CaptureDEcran #OpenSource #Rust #AgentsIA #ClaudeCode
