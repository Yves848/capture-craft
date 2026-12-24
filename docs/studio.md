# Composer et livrer des visuels

Ouvrir le **Studio de présentation** depuis l’éditeur ou le menu contextuel
d’une sélection dans la bibliothèque. **Composition** règle les pages, les
formats et les langues. **Éléments** gère les calques, les contenus localisés
et les détails. **Charte** rassemble fonds, palette, typographie et espacements.

- Une capture est liée au document et à son origine vérifiée, ou à un PNG
  autonome. Le Studio ne prend pas de PNG identifié comme original. Les
  masques précèdent toute mise en page. Un fichier manquant ou modifié
  suspend les visuels concernés. Un document non enregistré reste en mémoire.
- Le décor n’identifie pas la plateforme de provenance. Le navigateur
  commence sans adresse. Une adresse contenant des paramètres, un chemin
  privé reconnaissable ou un secret suspend la sortie.
- La grille, la superposition, la comparaison et la disposition éditoriale
  conservent les proportions. Recadrer et couvrir un élément demandent
  une confirmation visuelle. La vue à taille réelle donne un pixel par
  pixel de l’écran. Les repères et les liens ne sortent pas.
- Maj étend la sélection. Les flèches déplacent les éléments, Alt et les
  flèches les redimensionnent. Maj multiplie le pas par dix. Déplacer un
  élément au pointeur le fait passer au placement libre. Alt suspend
  l’aimantation. Un groupe peut se verrouiller, s’aligner à gauche ou en
  haut, et se répartir en largeur ou en hauteur.
- **Verrouiller** retient la place montrée dans chaque variante. Changer de
  disposition, ajouter un calque, un format ou une langue ne déplace plus
  l’élément. Avec **Cette variante uniquement**, le verrou ne vaut que pour
  le visuel courant.
- **Toutes les pages** place un titre, un logo ou une capture sur chaque page.
  La page passe en disposition libre et ses éléments gardent leur place, pour
  que rien ne vienne sous l’élément commun.
- Le détail possède une cible en pixels de sa source et un emplacement
  dans le visuel. **Tracer la cible** la dessine sur la capture. Elle s’y
  déplace et s’y taille ensuite, et un trait la relie à son agrandissement.
  Un masque sur la cible bloque l’agrandissement.
- Après remplacement d’une capture, le Studio cherche la cible dans chaque
  page et chaque langue où elle sert. Il montre l’ancien extrait et le
  nouveau côte à côte. **Placer la cible ici** l’accepte. Sans zone assez
  ressemblante, ou sans ancienne version protégée fiable, tracer la cible.
- Vérifier les contenus par langue. Seul un contenu explicitement commun
  peut servir dans plusieurs langues. Les retours à la ligne restent
  manuels. La proposition de taille respecte le minimum de la charte.
  Quand aucune taille ne tient, le Studio propose une autre disposition.
  L’accepter modifie le seul visuel courant. Le refus ne change rien.
- **Vérifier le lot** range les visuels par format, puis par langue et par
  page. Un défaut propre au portrait se voit ainsi d’un bloc.
- **Charte** liste les compositions du même projet, quand leurs captures sont
  rangées dans la bibliothèque, et signale celles qui ont une autre charte.
  **Reprendre cette charte** copie ses réglages, ses logos et son fond dans la
  composition ouverte. L’autre composition ne change jamais. Une charte garde
  cinq couleurs : importer une palette plus longue le dit.
- **Enregistrer sous…** garde le travail privé. Ranger les ressources
  graphiques avec le projet copie ses logos et fonds PNG dans un nouveau
  dossier. Les captures restent liées. **Créer un modèle sans contenu**
  retire textes, images, adresses, cibles, approbations et historique.
  Seule la police Inter intégrée est disponible. Une substitution demande
  de relire la composition. Le profil Confidentiel interdit l’écriture et
  l’export dans le Studio.

## Formats privés

L’[exemple bilingue](../essai/studio.json) illustre le format
`capture-craft/studio` en version 1. `actuel` est une composition,
`passe` et `futur` gardent ensemble au plus 64 états annulables.

Une composition lie un projet, un nom, une révision de modèle, une charte,
les ressources et leurs empreintes, une liste ordonnée de pages, des éléments
communs, des formats et des langues. Les références relatives partent du
dossier du fichier. Le modèle ne transporte aucun chemin. Les formats ont
de 64 à 8 192 pixels par côté dans la limite de 24 millions de pixels.
Les cadres partagés s’expriment en dix-millièmes des dimensions de sortie.
Une correction locale porte des pixels de sortie ou un nouveau corps de
texte. Les cibles des détails restent en pixels du rendu source.

Une variante a pour clé la page, le format et la langue. Son accord couvre
les pixels rendus et les dépendances résolues. Le reçu inclut le plan de
rendu et l’empreinte du PNG. Un changement de version de la capture ou du
masque rend le reçu inutilisable. Une modification dans une traduction
distincte ne change pas la version validée de l’autre langue.

## Commandes et rapport

```sh
ccraft studio verifier essai/studio.json
ccraft studio exporter essai/studio.json --page 1 --format portrait --langue en --sortie visuels
ccraft studio exporter essai/studio.json --sortie visuels --partiel
```

Les filtres sont répétables, avec l’identifiant stable de page, le nom du
format et le code de langue. Sans sélection le lot couvre toutes les
combinaisons. La vérification ne crée rien. L’export attend la validation
de tout le lot, sauf demande explicite de sortie partielle. Les noms
combinent rang, nom du visuel, format, langue et préfixe de l’empreinte.
Un fichier existant doit être identique. Un nouveau fichier est finalisé
par lien physique sans remplacement, ce qui requiert un système de fichiers
compatible. Après interruption relancer la même sélection. Les PNG terminés
sont conservés.

Le rapport JSON `capture-craft/lot-studio` version 1 donne `commande`,
`action`, `partiel`, `code` et `visuels`. Chaque entrée contient `cle`,
`rang`, `dimensions`, `etat`, `motifs` et `fichier` relatif ou nul.
Les états `pret`, `inchange`, `a_revoir`, `echec`, `ecrit` distinguent
une sortie prévue d’un fichier effectivement livré. Une donnée invalide
ou une erreur d’écriture donne 1, une syntaxe ou une sélection incorrecte
donne 2, un visuel en attente donne 3. Un lot complet donne 0. Le rapport
ne reprend aucun texte localisé ou OCR ni aucun chemin source. Ni envoi
ni publication automatique.
