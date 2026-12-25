# Capturer en défilant

Lance une sélection, presse **D** ou choisis **Défilement**. Trace une zone
entièrement contenue dans une seule fenêtre. Laisse la fenêtre au premier
plan et garde le panneau de suivi à côté de la zone tracée. Sous Hyprland, il
s’y ouvre de lui-même et reste devant les autres fenêtres. Il peut couvrir le
reste de la fenêtre, comme une page en plein écran l’y oblige. Sur la zone, il
arrête la prise et le dit. Toute autre fenêtre posée devant la cible, même
hors de la zone, arrête la prise. Le panneau ne demande aucune image tant que
tu n’as pas choisi **Démarrer**.

Fais défiler lentement, puis marque un arrêt à chaque vue. Vise au moins
un tiers de contenu commun avec la précédente. Pour un tableau, avance
horizontalement puis descends d’une vue. Reviens en sens inverse à la ligne
suivante. Règle la colonne, l’en-tête et le pied fixes en pixels avant le
départ, ou demande une estimation entre les deux premières prises. Un départ
de côté ne révèle que la colonne, un départ vers le bas que l’en-tête et le
pied : le panneau dit ce qui a été estimé et ce qui reste à régler. Corrige
les limites avant de reprendre le raccord.

- La carte numérote les vues dans l’ordre des prises et hachure ce qui
  manque. Le contour bleu situe la dernière vue. Clique ou fais glisser le
  pointeur sur la carte pour examiner un extrait à 1:1. Sur une prise très
  haute ou très large, la carte garde une largeur lisible, défile et suit la
  dernière vue. Elle reste affichée, avec les dimensions, pendant un raccord.
- Une correspondance exacte et unique permet d’ajouter des pixels. Les
  marges unies ne comptent pas comme repères. Une vue entièrement unie n’a
  pas de place prouvée : elle attend. Un trou, une grille répétitive ou une
  modification laisse aussi le résultat en attente.
- Après un trop grand saut, la vue est mise de côté et la prise se suspend.
  **Reprendre** suffit une fois : les vues qui ne touchent encore rien sont
  ignorées, et la vue mise de côté se raccorde quand le contenu la rejoint.
  Tant qu’elle attend, le panneau dit qu’elle n’est pas dans l’image, et rien ne
  sort.
- Avec un trou, **Garder la partie complète** retient le plus grand rectangle
  sans trou, dont le bouton donne les dimensions. Il s’ouvre et se découpe comme
  une prise entière. **Reprendre** ou **Revenir à la prise entière** rend le reste.
- Revenir sur une partie déjà prise ne la compte pas comme modifiée. Si un
  contenu a changé, le panneau montre à 1:1 ce qui est déjà assemblé et la
  nouvelle vue, à l’endroit du désaccord. **Annuler la dernière prise**, puis
  **Reprendre**, refait la vue. Tu peux aussi garder la portion vérifiée.
- **Pause**, Échap dans le panneau ou le raccourci de capture suspendent les
  prises. Une demande native déjà partie peut se terminer, son résultat est
  écarté pendant la pause. **Abandonner** libère la session sans écrire.
- Fermer le panneau, revenir à l’accueil ou quitter alors qu’une vue est assemblée suspend
  la prise et pose la question. **Ouvrir dans l’éditeur** la garde.
- **Ouvrir dans l’éditeur** remet une image en mémoire avec sa densité. Pose les
  masques et les annotations dans l’éditeur avant toute diffusion. Une capture
  confidentielle reste protégée en changeant de profil. **Ouvrir** et
  **Reprendre** répondent aussi pendant une vue : ils s’exécutent dès qu’elle
  est raccordée.

## Pilotage et autorisations

La capture ciblée garde l’identifiant, le processus, le titre et la géométrie
de la fenêtre. Un changement suspend la prise. Si la fenêtre a seulement été
déplacée, dégage-la et choisis **Reprendre** : la zone la suit. Si sa taille ou
son titre a changé, remets-les comme avant, ou retrace la zone. Une permission de
capture n’accorde aucun droit de piloter la molette.

| Système | Prise | Pilotage |
| --- | --- | --- |
| macOS | Autorisation d’enregistrer l’écran, ScreenCaptureKit | Autorisation d’accessibilité, événement de défilement adressé au processus choisi |
| Windows | Windows Graphics Capture | Message de molette envoyé à la fenêtre enfant au centre de la zone après vérification de son processus et de sa racine |
| Linux Hyprland | Fenêtre identifiable et capture ciblée par grim | Manuel. Aucun événement global ne vise la surface sous le pointeur |

Le mode automatique avance sur l’axe choisi. La session envoie une commande
puis attend la stabilisation avant la suivante. Change d’axe en pause.
Une application qui ignore ces messages ou charge lentement peut donner
une vue immobile. Dès le départ, le panneau dit que la zone ne défile pas
dans ce sens. Le délai et le nombre d’essais sont bornés. Si du contenu
arrive encore à la limite de durée, le panneau signale une page peut-être
sans fin. Une pause conserve le raccord précédent.

## Pages et recherche

**Découper et paginer** est accessible sur l’assemblage validé et dans le menu
de sortie de l’éditeur. Pour un résultat annoté ou masqué, utilise le menu de
l’éditeur. Il part du rendu aplati avec son filigrane. Ajuste largeur et hauteur,
la répétition des bandes et les coupures. Une coupure se glisse ou se tape, et
passer des images au PDF la garde. Chaque séparation sert à la fois
de fin et de début aux pages voisines. Un bouton cherche les espaces libres,
en hauteur et en largeur, sur un assemblage comme sur une image. Un
avertissement distingue la coupure du bas et celle de droite quand l’une
traverse du contenu. Un trait qui court d’une page à l’autre n’en est pas un.
Vérifie alors les deux pages.

Le dossier neuf `capture-pages` reçoit le PNG entier, les PNG numérotés
ou un PDF uniquement composé de pixels RVB opaques. L’aperçu reste pendant
l’export, qui compte les pages écrites. Interrompu, il ne laisse rien. Un
dossier déjà présent, un emplacement protégé et un disque plein ont chacun
leur message.

La commande **Lire les
zones** analyse des régions de 2 048 px au plus, qui se recouvrent de 1 024 px
en largeur et de 192 px en hauteur. Un mot coupé par la limite d’une région se
lit entier dans la voisine, et son masque proposé le couvre en entier. Au-delà
de 1 024 px de large, un mot d’un seul tenant peut rester coupé.
La recherche garde les positions distinctes d’un libellé répété. Un clic sur
une occurrence ouvre sa page. Le texte reste dans la session de consultation.
Fermer puis rouvrir les pages garde la lecture. Après une reprise, seules les
régions dont les pixels ont changé se relisent. L’index privé de la bibliothèque
reste séparé des exports.

## Budget et mesures

Les tuiles de 128 × 128 px utilisent quatre octets de couleur et deux pour
le rang d’acquisition. Le budget des tuiles est de 192 Mio. Avant d’ajouter
une vue, le moteur vérifie la place et tous les recouvrements. Une vue
découpée est limitée à 12 millions de pixels. La session garde la dernière
vue, une vue en attente et les observations de stabilisation en mémoire.
Ces tampons et la surface native de fenêtre s’ajoutent au budget des
tuiles. Le rendu entier est limité à 32 millions de pixels, comme chaque
page individuelle. Le panneau affiche en permanence ce qui est pris des deux
limites et prévient au dernier cinquième. Au-delà de 32 millions de pixels,
l’éditeur et le PNG entier se ferment, les pages restent. Le PDF accepte jusqu’à 160 Mio de flux d’images et la
découpe jusqu’à 4 096 morceaux. Aucun cache de session sur disque.

L’éditeur affiche une image plus grande que la plus grande texture de l’écran,
souvent 8 192 px de côté, en plusieurs dalles bord à bord. Au-delà de 67 millions
de pixels, soit 256 Mio de textures, il l’affiche réduite et le dit. Elle
s’annote et s’enregistre toujours entière.

`cargo run --release -p ccraft-coeur --example mesurer_defilement` exerce
65 vues fictives par axe, dont 64 raccords avec un recouvrement de moitié.
Les six essais occupent chacun 78 059 520 octets de tuiles. Les durées
ci-dessous excluent la capture native et l’affichage.

| Exécution | Dimensions finales | Médiane par raccord | 95e centile | Aperçu 480 px |
| --- | --- | --- | --- | --- |
| Linux x86-64 | 320 × 33 792 | 47,1 ms | 54,3 ms | 0,45 ms |
| Linux x86-64 | 33 792 × 320 | 51,8 ms | 60,8 ms | 0,48 ms |
| macOS sur M4 Max | 320 × 33 792 | 10,8 ms | 12,9 ms | 0,09 ms |
| macOS sur M4 Max | 33 792 × 320 | 12,1 ms | 14,2 ms | 0,09 ms |
| Windows x86-64 sous Wine | 320 × 33 792 | 49,0 ms | 58,5 ms | 0,46 ms |
| Windows x86-64 sous Wine | 33 792 × 320 | 54,0 ms | 65,2 ms | 0,48 ms |

Les lignes Linux datent du raccord par repères du 2026-12-24. Celles de
macOS et de Windows lui sont antérieures et restent à refaire.

Le pic résident du processus pour les deux axes est de 82 788 Kio sous
Linux et de 82 952 192 octets sous macOS, d’après `/usr/bin/time` avec
respectivement `-v` et `-l`. Pour l’exécutable Windows lancé sous Wine
sur le même poste Linux, la mesure de 96 328 Kio inclut le coût de
l’environnement de compatibilité. Les [machines de mesure](mesures-bibliotheque.md)
sont les mêmes que pour le catalogue. Le pilotage, les autorisations de
capture et les performances d’une fenêtre réelle restent à vérifier sur
chaque poste, en particulier sous Windows natif.
