# Conserver et réviser un guide

Dans la bibliothèque, choisis les captures puis **Exporter un mode opératoire**.
Pour un export ponctuel, donne un titre, écris les légendes puis exporte. Pour y
revenir, clique sur **Garder un brouillon**. Le bouton dossier **Guides et versions**
ouvre aussi l’historique quand aucune capture n’est sélectionnée.

Duplique une étape pour réutiliser son image avec une autre légende. Les flèches
déplacent l’étape entière. Une source déplacée dans un autre projet est retrouvée
quand une seule capture possède le même original et les mêmes annotations. Si
l’association est incertaine, utilise **Rattacher** et garde un nouveau brouillon.
Un PNG autonome ne contient aucune annotation modifiable.

**À traiter seulement** et F6 facilitent la relecture. Examine les rendus et confirme
les masques de chaque capture concernée avant de la valider. Vérifie le titre,
l’ordre et les légendes dans **Aperçu du guide**. **Créer la version validée**
conserve une nouvelle révision. Ouvrir une révision antérieure puis enregistrer crée
une autre branche de l’historique. Le profil Confidentiel empêche l’écriture du guide.

## Ligne de commande

Dans le dossier d’une révision, commence par lire ses identifiants. Le second exemple
associe une nouvelle image à l’étape nommée `e1`. Remplace ce nom par l’identifiant
affiché dans ton premier résultat. Répète `--etape` pour associer d’autres candidats.

```sh
ccraft guide analyser guide.json
ccraft guide analyser guide.json --etape e1 candidat.png
ccraft guide regenerer guide.json --sortie lecture
```

L’analyse compare chaque candidat au rendu conservé, au pixel près. Elle ne modifie
aucune décision. Les résultats JSON indiquent `guide`, `revision`, `verdict`, `ecrit`
et `etapes`. Une étape porte un `id`, un `etat`, un `motif` éventuel et, quand une
comparaison réussit, le verdict et les nombres de pixels et régions concernés.
Un contrôle impossible demande une intervention. Le rapport ne reproduit ni texte
reconnu, ni légende, ni image.

| Code | Signification |
| --- | --- |
| 0 | Version validée. Pour une régénération, le dossier a été écrit. |
| 1 | Guide illisible ou destination indisponible, dont un nom déjà pris. |
| 2 | Appel incorrect, étape inconnue ou dupliquée. |
| 3 | Révision humaine nécessaire. Aucun dossier produit. |

## Format de travail privé

Le dossier `guides` est à côté du fichier de configuration. Chaque sous-dossier
`revision-…` contient son propre `guide.json` au format `capture-craft/guide`,
version 1. Le manifeste conserve les identifiants du guide, de la révision et du
parent éventuel, la date, le titre, le terme utilisé pour numéroter les étapes,
les étapes dans l’ordre et l’empreinte d’approbation éventuelle.

Chaque entrée associe l’identifiant de l’étape à sa source, son nom, sa légende, son
état, ses contrôles et les empreintes des fichiers. Le sous-dossier de même identifiant
contient le rendu `rendu.png`, l’original `.originaux/capture.png` et, pour une
capture modifiable, `capture.json`. Le SHA-256 du document est calculé avec un chemin
d’origine normalisé pour suivre les déplacements. Les empreintes détectent les
modifications accidentelles. Elles ne prouvent pas l’identité de l’auteur.

**Garde ce dossier privé.** Il contient les pixels d’origine sous les masques et les
informations de provenance. Le dossier de lecture, créé à part, contient uniquement
`README.md` et les PNG aplatis numérotés.
