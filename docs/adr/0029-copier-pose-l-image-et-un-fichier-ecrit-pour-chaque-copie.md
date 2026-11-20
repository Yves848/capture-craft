# ADR 0029 — Copier pose l'image et un fichier, écrit pour chaque copie

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : ce que le presse-papiers reçoit quand on copie une image (issue #32), sous
  macOS et sous Windows : l'image, et un fichier qui la porte — lequel, où, combien de
  temps. Prolonge #19, qui a fait du PNG le seul format de l'image copiée sous macOS.

## Contexte

Copier posait l'image seule : `public.png` sous macOS, et sous Windows ce qu'écrit la copie
d'egui, un PNG et `CF_DIBV5`. Certaines destinations ne prennent qu'un fichier : un champ
de téléversement, le Finder ou l'Explorateur, certaines messageries. CleanShot X pose par
défaut le fichier et l'image
([analyse](../analyse/cleanshot-x-application.md#le-presse-papiers--fichier-et-image)).

Ce qui ne doit pas céder :

- **ce qui sort est aplati** (spécification, § 5, exigence 2) : jamais l'original ;
- **le fichier montre exactement l'image copiée** — c'est la panne que l'issue nomme, et
  elle ne se voit qu'une fois collé, chez le destinataire ;
- **un fichier posé ne disparaît pas avant d'avoir été collé**.

La copie part de quatre endroits : la vignette, la bibliothèque, le tiroir et l'éditeur.
Les trois premiers ont l'image visible de la bibliothèque, qui est souvent l'image copiée,
mais pas toujours : un filigrane peut ne se poser qu'à la copie (ADR 0020). L'éditeur copie
le document tel qu'il est, enregistré ou non : aucun fichier ne le porte.

Sous Windows, la copie d'egui écrit un PNG à elle, qui perd la densité (ADR 0028).

## Options pesées

**Quel fichier.**

| Option | Ce qui en découle |
|---|---|
| L'image visible de la bibliothèque | Rien à écrire. Mais elle diffère de l'image copiée quand le filigrane ne se pose qu'à la copie, et l'éditeur n'en a pas. Mettre la capture à la corbeille avant de coller laisse au presse-papiers un fichier qui n'existe plus. |
| Elle quand elle est l'image copiée, sinon l'image seule | La même copie se colle dans un champ de téléversement depuis la vignette, et pas depuis l'éditeur, sans qu'on sache pourquoi. La corbeille casse encore le collage. |
| **Un fichier écrit pour chaque copie** | Un seul chemin. Le fichier porte les octets mêmes du PNG posé : il ne peut pas montrer autre chose. La corbeille n'y touche pas. Il en coûte une écriture par copie, et un dossier à vider. |

**Où l'écrire.**

- *Le dossier temporaire du système* : macOS et Windows le vident d'eux-mêmes, peut-être
  sous une copie qui attend d'être collée.
- **Le dossier des caches de l'utilisateur, `Capture-Craft/copies`** : seul Capture-Craft
  y efface quelque chose.

**Quand l'effacer.**

- *Au lancement* : la dernière copie peut attendre d'être collée, des jours plus tard, et
  Capture-Craft avoir été relancé entre-temps.
- **À la copie suivante, celles de plus d'un jour** : la copie posée n'est jamais effacée.
  Celle qu'elle remplace reste un jour, pour une destination qui lirait son fichier en
  retard.

## Décision

1. **Copier pose l'image et un fichier**, sous macOS et sous Windows. Le fichier s'écrit pour
   chaque copie, dans un dossier à elle, sous le nom de la capture. Il porte les octets du
   PNG posé.
2. **Le dossier des copies** est `Capture-Craft/copies` dans les caches de l'utilisateur :
   `~/Library/Caches` sous macOS, `%LOCALAPPDATA%` sous Windows. Chaque copie y a un dossier
   nommé de son instant, en millisecondes. Après chaque copie réussie, les dossiers de plus
   d'un jour s'effacent, sauf celui de la copie posée. Un dossier dont le nom n'est pas un
   instant n'est pas touché.
3. **Sous macOS**, le presse-papiers reçoit un seul élément : `public.png`, puis
   `public.file-url`. Le système en tire le TIFF pour qui le demande, et les anciens types
   de fichier.
4. **Sous Windows**, Capture-Craft écrit lui-même le presse-papiers : son PNG, sous
   « PNG », densité comprise ; `CF_DIBV5`, pour les applications qui ne lisent pas le PNG,
   densité comprise ; puis le fichier, en `CF_HDROP`. Une application prend le premier
   qu'elle sait lire.
5. **Un fichier qui ne s'écrit pas fait échouer la copie**, et le dit : copier l'image seule,
   sans prévenir, reviendrait à la seconde option.
6. **Sous Linux**, la copie reste celle d'egui, sans fichier.

## Conséquences

- Coller dans le Finder ou l'Explorateur crée un fichier au nom de la capture. Une copie
  depuis l'éditeur se nomme comme son export, `…-annotee.png`.
- Sous Windows, la copie dit maintenant la densité : la limite que laissait l'ADR 0028 est
  levée.
- Une application qui préfère le fichier à l'image peut joindre une pièce au lieu de montrer
  l'image. Si c'est le cas d'une destination courante, un réglage *l'image seule* pourra
  suivre, comme CleanShot X en propose un.
- Le dossier des copies garde au plus un jour de copies, plus la dernière.
- **Gardé par des essais vus échouer** :
  - un fichier qui n'est pas le PNG posé ;
  - deux copies qui partagent un fichier ;
  - un nom qui garde un dossier ;
  - la copie posée effacée ;
  - un dossier étranger effacé ;
  - une copie récente effacée ;
  - un `CF_DIBV5` à l'envers, en RVBA ou sans densité ;
  - sous macOS, sur un presse-papiers à part : le fichier absent, le PNG plus en tête.
- **Tenu par la lecture seule** : le même PNG pour le fichier et pour l'image, dans
  `plateforme::copier_image`.
- **Jamais vus** :
  - la copie sous Windows, seulement compilée ;
  - une application sandboxée de macOS — Mail, Notes — qui lit le fichier.

## Suites

- L'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).
- Le réglage *l'image seule*, si une destination courante le demande.
