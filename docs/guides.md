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

## Actualiser une capture

Dans l’éditeur, le menu de **Copier** propose **Actualiser la capture**. Dans un
brouillon, **Actualiser la capture** concerne une étape. **Actualiser la série**
prépare une file d’identifiants. Suspendre permet de reprendre la série dans le
dialogue. Sauter laisse l’étape non vérifiée. Après chaque prise acceptée, un
nouveau brouillon garde le résultat. Les révisions déjà écrites restent disponibles.

Choisis une image, colle-la ou reprends la zone de cette étape. En cas de doute
sur l’écran, refais la sélection ou annule. Les objets viennent du document en
cours. Si la source était aplatie, on ne peut pas retrouver les objets qu’elle
contenait. À dimensions exactement doubles ou moitié, les coordonnées sont
reportées à la nouvelle échelle. Un cadrage que le document ne permet pas
de reprendre doit être corrigé avant la nouvelle prise.

Examine **Avant** et **Après**. Vérifie les masques avant de chercher les autres
cibles. Même un masque pixelisé est rendu opaque pour cette recherche. La lecture
de texte et la recherche d’un motif dans le voisinage s’effectuent en mémoire.
Les boutons de même nom sont proposés séparément. Clique dans **Après** pour
désigner une cible à la main. Le centre de la lentille se règle indépendamment du
détail agrandi. Une correction de libellé porte sur une occurrence de la consigne ou
du texte associé à l’objet.

Une prise acceptée dans l’éditeur ouvre un document distinct en mémoire. Dans un
guide, `source` vaut alors `@revision` et les pixels de l’étape appartiennent
à cette révision. La vérification porte sur son original, son document et son
rendu. Le champ `zone` permet de reprendre la même sélection si l’écran convient.

## Rapprocher un README retouché

Ouvre la version ayant servi à l’export puis prépare les nouvelles légendes et
l’ordre souhaité. **Rapprocher un README** demande la copie modifiée par
l’auteur. L’application montre la version de départ, le texte de l’auteur et la
proposition. Les ajouts indépendants suivent l’étape concernée. Les titres et
liens d’illustration générés sont renumérotés. Une structure qu’on ne reconnaît
plus demande de rapprocher les textes complets à la main.

Choisis la formulation voulue pour chaque bloc ou réécris son résultat Markdown.
Les légendes ordinaires restent échappées. Les décisions figurent dans `fusion`
avec l’empreinte du README et celle du plan proposé. Elles peuvent rester en
attente dans un brouillon. Une modification ultérieure du plan ou du fichier
invalide le rapprochement. L’export crée un nouveau dossier et laisse le
README de l’auteur intact.
