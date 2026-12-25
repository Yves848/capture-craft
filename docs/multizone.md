# Capture multizone

Pendant une capture, choisis **Multizone** ou appuie sur **Z**. Trace un
rectangle par extrait sur les écrans figés. Chaque relâchement ajoute une zone.
La capture simple garde son geste habituel. Appuie sur **H** pour dégager le
haut et le bas d’un écran, puis à nouveau sur **H** pour réafficher les commandes.

## Ajuster les extraits

Un contour vert suggère un élément aux bords contrastés. Clique pour le choisir
ou dessine librement. L’aimant recherche quatre ruptures de couleur dans
l’image locale. Il peut manquer un champ à coins arrondis, un bouton peu
contrasté ou un élément dont le texte traverse la zone de mesure. Désactive-le
avec **A**. Pour déplacer un extrait, fais-le glisser. Pour en modifier les
limites, tire une poignée. Si des zones se superposent, sélectionne la miniature
voulue avant d’utiliser les flèches.

| Geste au clavier | Résultat |
| --- | --- |
| E puis N | Choisir le prochain écran et ajouter un rectangle centré. N seul utilise l’écran courant. |
| Flèches | Déplacer d’un pixel physique. Avec Maj, avancer de dix pixels. |
| Alt + flèches (Option sur Mac) | Ajuster la largeur ou la hauteur en gardant le coin supérieur gauche. |
| Page précédente / suivante | Sélectionner la zone précédente ou suivante. Avec Ctrl, changer son rang. |
| Suppr ou Retour arrière | Retirer la zone active. |
| ⌘ Z sur Mac, Ctrl Z ailleurs | Annuler un geste ou une modification de la composition. |
| Tab et Maj Tab | Parcourir les commandes du panneau. |
| P | Déplier ou replier l’aperçu. |
| Entrée | Copier et ranger le montage dans la bibliothèque. |
| Ctrl + Entrée (⌃ sur Mac) | Copier uniquement et montrer la vignette temporaire. |
| Échap | Abandonner la sélection. Les exports et modèles explicitement enregistrés restent sur disque. |

Ces raccourcis de sélection s’utilisent hors des champs de saisie. Dans un
champ, termine la saisie avant d’ajuster une zone. Sur les claviers Mac
compacts, Fn avec les flèches haut et bas donne les touches de page.

## Composer et sortir

Dans **Disposition**, choisis une colonne, une ligne ou une grille. La largeur
de chaque colonne et la hauteur de chaque rangée suivent l’extrait le plus grand.
L’alignement s’applique à l’intérieur des cases. Les marges et l’espacement se
règlent de 0 à 256 pixels. Les miniatures se glissent les unes sur les autres.
Les indices suivent leur ordre. **Numéroter le montage** ajoute les pastilles à
l’image finale. Contrôle leur position dans **Aperçu**, surtout sur les petites zones.

Un rectangle appartient à un seul écran. Le mode **Positions** conserve les
écarts dans le repère du bureau, même à gauche ou au-dessus de l’écran
principal. Pour plusieurs densités dans ce repère, il adapte les positions et
agrandit les zones moins denses sur la grille la plus fine. La colonne, la ligne
et la grille gardent chaque extrait à sa résolution d’origine. Les espaces
vides sont transparents ou remplis avec la couleur choisie. Le fond est neuf.

Le montage accepte 64 zones, 65 535 pixels par axe et 33 554 432 pixels au total.
Un bureau trop étendu ou une géométrie indisponible peut empêcher **Positions**.
Une autre disposition reste disponible. L’aperçu réduit précède le cadre, la
réduction à 1× et le filigrane éventuellement configurés pour la sortie.

**PNG séparés** écrit dans un dossier existant. Saisis ou colle son chemin
complet. Indique un préfixe comme `rapport` et clique sur **Enregistrer les PNG**.
Les fichiers vont de `rapport-01.png` à `rapport-64.png` au plus. Ils respectent
les réglages de filigrane et de densité de l’enregistrement. Les numéros du
montage et les marges en sont absents. Tout nom déjà pris bloque le départ.
En cas de panne pendant l’écriture, vérifie les fichiers déjà créés, puis
choisis un autre nom. Termine par **Échap** si tu veux seulement ces fichiers.

## Répéter une capture

Dans **Modèles**, donne un nom court à ta sélection et enregistre-la.
Sur une autre capture, choisis **Réutiliser**. Les coordonnées suivent la
résolution de chaque écran par rang. Si un écran manque, rebranche-le et
relance la capture ou trace les zones à la main. Le modèle ne suit pas une
fenêtre déplacée. Examine les rectangles et le montage, corrige-les puis coche
**J’ai vérifié ces zones** dans **Aperçu**. Modifier un rectangle ou la
composition révoque le contrôle.

Les fichiers locaux se trouvent dans `multizone/` à côté de
`configuration.json`. Ils contiennent les dimensions des écrans, les
rectangles et les réglages de composition. Leur nom correspond au nom donné.
Pour enlever un modèle, supprime son fichier JSON puis rouvre **Modèles**.

## Confidentialité

Le bureau figé sert au choix des zones en mémoire. Le document a pour origine
le seul montage, sans titre de fenêtre. La bibliothèque, la reconnaissance de
texte et le presse-papiers reçoivent uniquement cette image ou son rendu.
Les pixels des interstices transparents ont les quatre composantes à zéro.
Un détail sensible **dans** un rectangle reste visible. Vérifie chaque
miniature. Avec un profil qui exige un contrôle, la validation ouvre le
montage dans l’éditeur en mémoire et l’export direct de PNG séparés est bloqué.

Pour essayer la fonction sur macOS, Windows et Linux avec Hyprland, suis le
[parcours d’essai](../essai/NOTES-PAR-VERSION.md).
