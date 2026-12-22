# Capturer en défilant

Lance une sélection, presse **D** ou choisis **Défilement**. Trace une zone
entièrement contenue dans une seule fenêtre. Laisse la fenêtre au premier
plan et place le panneau de suivi hors de celle-ci. Le panneau ne demande
aucune image tant que tu n’as pas choisi **Démarrer**.

Fais défiler lentement, puis marque un arrêt à chaque vue. Vise au moins
un tiers de contenu commun avec la précédente. Pour un tableau, avance
horizontalement puis descends d’une vue. Reviens en sens inverse à la ligne
suivante. Règle la colonne, l’en-tête et le pied fixes en pixels avant le
départ, ou demande une estimation entre les deux premières prises. Corrige
les limites avant de reprendre le raccord.

- Le contour bleu de la carte situe la dernière vue. Clique ou fais glisser
  le pointeur sur la carte pour examiner un extrait à 1:1.
- Une correspondance exacte et unique permet d’ajouter des pixels. Un trou,
  une grille répétitive ou une modification laisse le résultat en attente.
  Les deux vignettes montrent les vues à comparer. Reviens sur une bande
  intermédiaire et reprends. Tu peux aussi garder la portion vérifiée.
- **Pause**, Échap dans le panneau ou le raccourci de capture suspendent les
  prises. Une demande native déjà partie peut se terminer, son résultat est
  écarté pendant la pause. **Abandonner** libère la session sans écrire.
- **Ouvrir dans l’éditeur** remet une image en mémoire avec sa densité. Pose les
  masques et les annotations dans l’éditeur avant toute diffusion. Une capture
  confidentielle reste protégée en changeant de profil.

## Pilotage et autorisations

La capture ciblée garde l’identifiant, le processus, le titre et la géométrie
de la fenêtre. Un changement demande de revoir la cible. Une permission de
capture n’accorde aucun droit de piloter la molette.

| Système | Prise | Pilotage |
| --- | --- | --- |
| macOS | Autorisation d’enregistrer l’écran, ScreenCaptureKit | Autorisation d’accessibilité, événement de défilement adressé au processus choisi |
| Windows | Windows Graphics Capture | Message de molette envoyé à la fenêtre enfant au centre de la zone après vérification de son processus et de sa racine |
| Linux Hyprland | Fenêtre identifiable et capture ciblée par grim | Manuel. Aucun événement global ne vise la surface sous le pointeur |

Le mode automatique avance sur l’axe choisi. La session envoie une commande
puis attend la stabilisation avant la suivante. Change d’axe en pause.
Une application qui ignore ces messages ou charge lentement peut donner
une vue immobile. Vérifie la dernière vue. Le délai et le nombre d’essais
sont bornés. Une pause conserve le raccord précédent.

## Pages et recherche

**Découper et paginer** est accessible sur l’assemblage validé et dans le menu
de sortie de l’éditeur. Pour un résultat annoté ou masqué, utilise le menu de
l’éditeur. Il part du rendu aplati avec son filigrane. Ajuste largeur et hauteur,
la répétition des bandes et les coupures. Chaque séparation sert à la fois
de fin et de début aux pages voisines. Un bouton cherche les espaces libres.
Vérifie les deux pages en cas de coupure à travers du contenu.

Le dossier neuf `capture-pages` reçoit le PNG entier, les PNG numérotés
ou un PDF uniquement composé de pixels RVB opaques. La commande **Lire les
zones** analyse des régions de 2 048 px au plus, avec 192 px de recouvrement.
La recherche garde les positions distinctes d’un libellé répété. Un clic sur
une occurrence ouvre sa page. Le texte reste dans la session de consultation.
L’index privé de la bibliothèque reste séparé des exports.

## Budget et mesures

Les tuiles de 128 × 128 px utilisent quatre octets de couleur et deux pour
le rang d’acquisition. Le budget des tuiles est de 192 Mio. Avant d’ajouter
une vue, le moteur vérifie la place et tous les recouvrements. Une vue
découpée est limitée à 12 millions de pixels. La session garde la dernière
vue, une vue en attente et les observations de stabilisation en mémoire.
Ces tampons et la surface native de fenêtre s’ajoutent au budget des
tuiles. Le rendu entier est limité à 32 millions de pixels, comme chaque
page individuelle. Le PDF accepte jusqu’à 160 Mio de flux d’images et la
découpe jusqu’à 4 096 morceaux. Aucun cache de session sur disque.

`cargo run --release -p ccraft-coeur --example mesurer_defilement` exerce
65 vues fictives par axe, dont 64 raccords avec un recouvrement de moitié.
Les six essais occupent chacun 78 059 520 octets de tuiles. Les durées
ci-dessous excluent la capture native et l’affichage.

| Exécution | Dimensions finales | Médiane par raccord | 95e centile | Aperçu 480 px |
| --- | --- | --- | --- | --- |
| Linux x86-64 | 320 × 33 792 | 41,4 ms | 48,3 ms | 0,47 ms |
| Linux x86-64 | 33 792 × 320 | 44,9 ms | 53,4 ms | 0,48 ms |
| macOS sur M4 Max | 320 × 33 792 | 10,8 ms | 12,9 ms | 0,09 ms |
| macOS sur M4 Max | 33 792 × 320 | 12,1 ms | 14,2 ms | 0,09 ms |
| Windows x86-64 sous Wine | 320 × 33 792 | 49,0 ms | 58,5 ms | 0,46 ms |
| Windows x86-64 sous Wine | 33 792 × 320 | 54,0 ms | 65,2 ms | 0,48 ms |

Le pic résident du processus pour les deux axes est de 79 092 Kio sous
Linux et de 82 952 192 octets sous macOS, d’après `/usr/bin/time` avec
respectivement `-v` et `-l`. Pour l’exécutable Windows lancé sous Wine
sur le même poste Linux, la mesure de 96 328 Kio inclut le coût de
l’environnement de compatibilité. Les [machines de mesure](mesures-bibliotheque.md)
sont les mêmes que pour le catalogue. Le pilotage, les autorisations de
capture et les performances d’une fenêtre réelle restent à vérifier sur
chaque poste, en particulier sous Windows natif.
