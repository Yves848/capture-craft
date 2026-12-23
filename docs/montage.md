# Montage évolutif

Ouvre une capture dans l’éditeur. Dans le menu des sorties, choisis **Montage
évolutif**. La palette de commandes (⌘ K ou Ctrl K) le trouve aussi. Le
plateau contient une copie de la capture ouverte, avec son cadrage et ses
annotations. **Retour à l’éditeur** retrouve le document initial.

## Réunir les extraits

- **Plateau flottant** garde une petite fenêtre au premier plan. Choisis
  **Capturer** pour la masquer pendant la prise. La sélection revient dans
  le plateau. Échap revient sans rien ajouter. **Revenir au montage**
  rétablit la fenêtre de travail.
- Pendant la sélection, **Z** ouvre [Multizone](multizone.md). Trace les
  rectangles sur les écrans, puis **Ajouter au plateau**. Chaque zone devient
  un extrait distinct. Les pixels entre les rectangles restent exclus.
- **Bibliothèque** ouvre le dossier des captures. Choisis une image visible
  pour reprendre aussi son document associé. **Fichier** ouvre un PNG ou
  un document JSON. **Coller** accepte un fichier copié ou une image.
- Glisse une miniature sur une autre, ou utilise **Monter**, **Descendre**
  ou Alt (Option sur Mac) avec les flèches haut et bas. Le numéro suit
  l’ordre. La légende suit l’extrait. **Dupliquer** permet de comparer deux
  cadrages de la même prise. **Retirer** laisse la source intacte.

## Composer et corriger

Sélectionne la miniature ou l’image. **Colonne**, **Ligne** et **Grille**
répartissent les extraits. **Libre** reprend leurs positions à l’écran.
Glisse une image pour aligner ses bords ou son centre sur les guides.
Maintiens Alt ou Option pour suspendre l’aimantation. En cas de chevauchement,
le dernier extrait de la liste passe au premier plan.

Modifie **Taille** en pourcentage, **Bordure** en pixels et **Ombre** sur
l’extrait actif. **Espacement** règle les intervalles et la marge générale.
La légende apparaît sous l’image. Les numéros du plateau servent au classement.

Choisis **Modifier cet extrait** et trace une flèche, une ellipse, un
rectangle ou un masque opaque. **Sélection** déplace une annotation.
**Recadrer** garde la partie tracée. **Rétablir le cadrage** retrouve
l’image entière. Un changement sur une illustration exige une nouvelle
vérification visuelle avant de l’adopter. **Terminer** retrouve la disposition.

**Annuler** et **Rétablir** parcourent les 32 dernières opérations en mémoire.
**Versions précédentes** garde jusqu’à huit états de chaque extrait avec le
projet. Choisis une version pour ne modifier que sa prise, ses annotations et
son cadrage. La légende, la présentation et les autres extraits restent en place.

## Reprendre un seul extrait

1. Choisis sa miniature puis **Reprendre cet extrait**. Relance la prise,
   choisis une autre zone, ouvre une image ou colle-la.
2. Une zone se retrouve grâce au nom, à la géométrie et à la définition de son
   écran. Une fenêtre choisie avec le sélecteur peut se déplacer si son
   application et son titre restent uniques, sur un seul écran, à taille
   identique. En cas de doute, sélectionne la zone manuellement.
3. Compare les deux vues. Vérifie les masques en premier. La recherche
   locale de texte et de détails visuels attend cette vérification. Vérifie
   chaque proposition, surtout quand un montant ou un libellé se répète.
   Clique dans la nouvelle image pour corriger une position.
4. Confirme les annotations et les formes avant d’adopter la nouvelle
   prise. **Annuler** laisse l’extrait précédent intact. Si la taille ne
   permet plus de placer les annotations, reprends un cadre plus large.

## Conserver le travail et livrer les images

**Enregistrer sous…** crée un fichier privé `.ccmontage`. Il contient les
originaux, y compris les pixels sous les masques ou hors cadrage, les
documents, les versions et les repères de prise. Il n’est pas chiffré.
Garde-le dans un dossier protégé. Choisis un nouveau nom pour chaque
enregistrement. **Ouvrir un montage** le relit sans rechercher les originaux
sur le disque. Les contrôles de sortie sont à refaire.

**Aperçu du PNG** affiche le rendu. **Voir à 100 %** permet de le parcourir
à taille réelle. Vérifie aussi les parties que d’autres extraits recouvrent
avant de sortir des PNG séparés. Les masques deviennent opaques. Coche le
contrôle avant de copier, d’exporter le PNG ou de choisir un dossier pour
les fichiers `montage-01.png`, `montage-02.png`, etc. Les PNG séparés gardent
l’habillage et la légende de chaque extrait. Les sorties excluent originaux,
coordonnées de reprise et historique. Toute modification annule la vérification.

Le profil Confidentiel maintient le montage en mémoire et empêche copie et
écriture, même si on retire ensuite l’extrait confidentiel. Les autres règles
de partage et le filigrane du profil s’appliquent aux sorties. Un contrôle
obligatoire non satisfait bloque la livraison.

Un montage accepte 48 extraits, 64 millions de pixels environ pour les
sources cadrées et 32 millions environ pour le rendu. Un côté est limité à
32 768 pixels et le projet à 256 Mio. Réduis le cadrage ou le nombre
d’extraits si le montage dépasse ces limites.
