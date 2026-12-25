# Démo courte

Depuis la version 1.0.0 · Issues #216 à #227 · [Saisir l’instant](instant.md)

Une opération a échoué et le message s’est effacé presque aussitôt. Pour le
montrer à quelqu’un, tu peux conserver le rythme observé ou laisser l’erreur
affichée plus longtemps. La source reste en mémoire. Seul un enregistrement
explicite écrit une animation ou un dossier.

## Essayer sans filmer le bureau

1. Dans la **Bibliothèque**, ouvre le viseur **Saisir l’instant**, puis
   **Essayer la démo courte**. Les 51 prises fictives sur cinq secondes
   donnent cinq états. Va sur **Incident**. L’erreur E42 apparaît à 2,400 s
   et disparaît à 2,800 s.
2. Dans **Réglages**, passe à **Lecture guidée**. En maintenant l’incident
   pendant 2 000 ms, tu ajoutes 1,600 s. Le bandeau sous la fenêtre indique ce
   temps supplémentaire. La reprise reste à 2,800 s dans la source et passe à
   4,400 s en lecture. Désactive le guidage pour retrouver les temps initiaux.
3. Dans **Masques**, ouvre l’état 5. Le nom de l’archive s’est déplacé.
   Vérifie les deux rectangles opaques et coche **J’ai vérifié cet état**.
4. Dans **Livrer**, choisis un format, confirme la vérification de la série et
   clique sur **Préparer l’aperçu**. Relis le résultat avec Espace et les
   flèches. Début et Fin rejoignent les deux extrémités de la séquence.
   Choisis **Enregistrer l’animation** ou **Exporter le dossier complet**.

## Enregistrer une fenêtre ou une zone

Dans **Préparer**, actualise les fenêtres, choisis celle à montrer et dégage-la.
Garde le panneau de capture à côté. Pour cadrer une partie de la fenêtre,
prends d’abord une vue en **Différé**. Dans **Pellicule**, sélectionne **Zone
à observer**, puis trace ton cadre. Reviens dans **Préparer**, choisis **Démo
courte** et coche **Limiter la démo à la zone tracée**. Les parties des
masques qui recoupent cette zone restent protégées. La fenêtre doit garder
ses dimensions. Après un recadrage, efface la série pour choisir à nouveau
une fenêtre.

Choisis 5, 10, 15 ou 30 secondes, le délai de départ et l’intervalle entre
prises. La nouvelle session remplace la série précédente. Sur macOS et
Windows, tu peux demander à relever la position et le bouton de la souris à
chaque prise dans le cadre. Un clic rapide peut échapper à cet échantillonnage.
Sous Linux, une fenêtre identifiable sous Hyprland est nécessaire et les clics
se placent manuellement. Aucun son ni événement clavier n’est enregistré.
Ce que tu saisis peut néanmoins être lisible à l’écran.

Le panneau indique la progression, les prises et la mémoire consommée.
**Pause** suspend le décompte et **Reprendre** le poursuit. **Arrêter et
relire** conserve la partie déjà enregistrée. **Tout effacer** l’abandonne.
Fermer la bibliothèque avant d’avoir exporté te le demande : **Continuer** garde
la série, **Fermer et effacer** l’abandonne.
La perte de la fenêtre interrompt les prises. Le profil Confidentiel exclut
cet atelier.

## Reprendre une série et choisir le détail à montrer

Ouvre **Démo courte** depuis une série d’au moins deux prises sur 30 secondes
au maximum. Le départ correspond à la première prise conservée. Les états
identiques se partagent une image tant que le geste ne change pas. Si la
dernière vue d’une série importée de la pellicule est isolée et sans heure de
fin, sa présentation dure 100 ms par convention. L’intervalle maximal entre
prises renseigne sur les événements qui ont pu échapper à l’observation.

Sélectionne la vue importante et définis-la comme incident. Dans **Réglages**,
essaie le pointeur agrandi, le halo et la trajectoire. Les halos bleus signalent
les clics observés. **Placer un clic** ajoute un repère orange sur l’état
sélectionné. Il est identifié dans l’animation et les documents. Le zoom de
150 % ou 200 % vise le geste ou, à défaut, le changement visible entre deux
vues protégées. Si aucune cible n’est trouvée, indique un point avec un clic
manuel. Le zoom s’arrête à la fin de l’incident. Choisis 100 % pour le retirer.

## Protéger avant de partager

Dans **Masques**, parcours tous les états, y compris ceux que la cadence
d’export écartera. Un rectangle tracé ici couvre la série entière. Pour la
démo, une recherche locale ajoute des protections aux copies exactes du motif
masqué de la première vue. La couverture d’origine reste en place. Un contenu
modifié, redimensionné, partiellement caché ou apparu plus tard peut échapper
à cette recherche. Corrige les emplacements manquants à la main. Revois chaque
état signalé, puis confirme l’ensemble dans **Livrer**.

La vue est masquée avant zoom, réduction et encodage. Les contrôles de partage
et le filigrane configuré s’appliquent à l’export. Les protections ajoutées
automatiquement dans cet atelier concernent uniquement la démo et ses sorties.
Vérifie séparément toute autre sortie de la pellicule.

## Choisir un format et contrôler le fichier

- **GIF** offre 64, 128 ou 256 couleurs et une lecture en boucle ou 1, 3 ou
  5 lectures. Les temps sont arrondis au centième de seconde. Un intervalle
  inférieur à 20 ms impose de passer au MP4.
- **MP4** produit une vidéo H.264 silencieuse en local. Compare les qualités
  Compacte, Normale et Haute sur les petits caractères. Les dimensions sont
  paires. Le bandeau de guidage ou de repérage ajoute 36 pixels en hauteur.
- **Cadence de base** permet de garder toutes les prises ou de viser 10, 5,
  2 ou 1 image par seconde. L’incident, la reprise, les alertes retenues, les
  vues clés et les clics peuvent ajouter des images entre ces intervalles.

La pellicule dispose de 256 Mio. La cadence s’adapte aux dimensions.
L’aperçu limite les images à encoder à 128 Mio. En cas de dépassement, réduis
la largeur ou la cadence. Le fichier est encodé puis décodé en mémoire. Le
poids affiché est celui des octets enregistrés. **Revenir aux prises** permet
de modifier les réglages et de préparer une nouvelle sortie.

Avec un voisin distinct de chaque côté de l’incident, choisis un dossier
parent pour créer `demo-courte`. Il contient `demo.gif` ou `demo.mp4`, trois
PNG décodés de l’animation, `ticket.md` et `README.md`. Garde les six fichiers
ensemble pour préserver les liens. Les fichiers et dossiers existants sont
refusés.
