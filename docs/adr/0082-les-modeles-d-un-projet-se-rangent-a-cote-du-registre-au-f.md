# ADR 0082 — Les modèles d'un projet se rangent à côté du registre, au format du Studio

- **Date** : 2026-12-24
- **Statut** : proposé
- **Portée** : les modèles du Studio de présentation, leur place sur le disque et le nom sous
  lequel le Studio connaît un projet (critère 147.3, suivi #303). Complète
  l'[ADR 0076](0076-studio.md) et l'[ADR 0077](0077-catalogue-prive.md).

## Contexte

Le Studio savait écrire un modèle sans contenu dans un fichier choisi par son auteur, et rien de
plus. Le critère demande de prévisualiser, nommer, dupliquer, classer et modifier des modèles, et
d'en tirer une nouvelle annonce sans toucher à celle qui les a inspirés. Une liste suppose de
savoir où chercher, et pour quel projet.

Deux choses ne se voyaient pas :

- le format `capture-craft/studio` refuse tout champ inconnu. Une catégorie ajoutée au document
  le rendrait illisible à une version plus ancienne ;
- le Studio n'admet pour un projet qu'un identifiant sans espace ni accent. `Client A` et
  `Client B` y devenaient tous les deux `local`, l'absence de projet. Leurs modèles se seraient
  mélangés sans que rien le dise.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Un dossier privé, `.classement/modeles/<projet>/`, un fichier du format existant par modèle | Une liste par projet, sans rien configurer ; un fichier que toute version du Studio sait ouvrir ; il suit la bibliothèque quand on la déplace ou la sauvegarde | Un dossier caché de plus, écrit par plusieurs instances ; l'application répond de ses noms de fichiers | **retenue** |
| Rester aux fichiers libres, et retenir ceux que l'auteur a enregistrés | Rien à ranger : l'auteur voit ses fichiers, les partage et les efface comme les autres | Une liste de chemins qui casse dès qu'un fichier bouge, et qu'il faut bien garder quelque part ; aucun projet dans le chemin ; un modèle rangé dans un dossier partagé y mène tout le monde | écartée |
| Un seul registre des modèles, `modeles.json` | Catégories, rangs et noms libres, sans règle de nom de fichier | Un format de plus à versionner ; un fichier abîmé emporte tous les modèles | écartée |
| Les modèles dans `registre.json` | Un verrou et une sauvegarde déjà là | Le registre refuse les champs inconnus : une version plus ancienne ne le lirait plus, et bloquerait le classement des captures | écartée : la panne toucherait autre chose que les modèles |

Rester aux fichiers libres était la voie tentante : l'export existait, et il ne coûtait que
d'amender le critère. Elle est écartée pour sa panne. Un lien rompu et un modèle jamais rangé y ont
la même apparence, une ligne qui manque, et la séparation des projets repose sur le soin de
l'auteur. L'export dans un fichier reste, pour transmettre un modèle.

## Décision

```text
.classement/
  registre.json
  modeles.ecriture                    le verrou, commun à toutes les instances
  modeles/
    Acme/
      annonce.json                    sans catégorie
      salons/
        stand.json                    dans la catégorie « salons »
```

**Le fichier fait foi.** Son nom est celui du modèle, son dossier est sa catégorie. Renommer ou
classer déplace le fichier et ne change pas son contenu. Un fichier que cette version ne lit pas
garde ainsi un nom à l'écran, et rien ne l'écrit.

**Un nom ne sert qu'une fois par projet**, casse et catégorie mises à part : une composition ne
retient de son modèle que ce nom et la révision. Les noms sont des identifiants que Windows ne
réserve pas. `Acme` et `acme` sont le même dossier sous les trois systèmes, parce qu'une
bibliothèque passe de l'un à l'autre.

**Rien n'entre ni ne sort sans être vidé.** L'écriture et la lecture passent par la fonction qui
retire images, textes, adresses, chemins, accords et historique. La vignette se dessine de la mise
en page seule, en mémoire, et n'est écrite nulle part.

**Seul un geste exprès change un modèle.** « Modifier » l'ouvre, « Enregistrer le modèle » écrit la
révision suivante. L'écriture compare d'abord le fichier à ce que la fenêtre en avait lu : une autre
instance qui l'a changé se voit, et rien n'est remplacé. Une composition porte sa propre copie de la
charte. Celle qui est déjà validée garde donc sa charte, sa révision et ses accords.

**Le projet garde son nom quand le format l'admet.** Sinon, le Studio lui donne ses lettres et huit
caractères d'empreinte : `Client A` devient `Client-A-` suivi d'une empreinte, la même sur
toutes les machines.

Le profil Confidentiel lit les modèles et n'écrit rien, ni dossier ni verrou.

## Conséquences

- **Ce que ça coûte** : le nom du projet n'est plus beau dans le Studio dès qu'il porte une espace ou
  un accent. Une composition déjà enregistrée sous `local` y reste. Pour la relier à son projet, il
  faut changer son champ « Projet ».
- **Un projet renommé dans la bibliothèque laisse ses modèles sous l'ancien nom.** Les captures
  d'un projet renommé dans le gestionnaire de fichiers ont le même sort
  ([ADR 0045](0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md)).
- **Aucun geste ne retire un modèle.** Il s'efface dans le dossier, à la main.
- **Le dossier n'est pas un cache.** Il se sauvegarde avec le registre. La corbeille, le nettoyage et
  `ccraft bibliotheque` ne le parcourent pas, et ses octets n'entrent pas dans le bilan d'espace.
- **Ce que ça ferme** : l'arborescence devient un contrat. Un étage de catégories, pas plus.
- **Ce qui la remettrait en cause** : des modèles partagés entre plusieurs personnes. Un dossier
  privé n'a ni droits, ni auteur, ni fusion.
