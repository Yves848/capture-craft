---
name: Capture-Craft
description: Site public et guide utilisateur. Littoral nocturne, bleu de sélection et cyan.
colors:
  night: "#060c1c"
  ice: "#72dcff"
  lagoon: "#61e5e3"
  action: "#0965d9"
  paper: "#f7faff"
  ink: "oklch(21% 0.028 262)"
  link: "oklch(53.2% 0.205 260.6)"
  app-chrome: "#161a2a"
  app-selected: "#2d74dc"
---

# Littoral

Le rapprochement avec RelyoHub se voit dès le premier écran. Une navigation compacte sur
fond nuit surplombe un paysage, un titre centré et une fenêtre de l’application. Capture-Craft
se reconnaît à son icône, au bleu de sélection, à la lumière turquoise et à l’annotation
rouge sur le billet. La première vue montre un geste réel de l’outil.

## Couleurs et images

| Usage | Règle |
| --- | --- |
| Navigation et ouverture | Fond nuit, texte blanc, liens secondaires bleu pâle, action de téléchargement bleue |
| Titre d’accueil | Première ligne blanche, seconde ligne du bleu glace au turquoise |
| Démonstration | Chrome sombre de l’application. Les icônes et les couleurs suivent les sources Rust |
| Guide | Fond très clair et encre ardoise, ou leurs variantes sombres. Bleu pour les liens et la fiche courante |
| État de publication | Le texte « En essai » ou « In testing » est explicite et accompagne le titre jusque dans les renvois |
| Avertissements | Pictogramme et explication écrite. Une donnée sensible est couverte par un aplat dans le rendu annoté |

Le paysage **littoral.webp** est une création générée pour le site. Il sert de fond décoratif.
Laisser le centre au titre et au produit, les falaises sur les côtés. Le bandeau du guide
en retient la ligne d’horizon. L’image, les fontes et les icônes sont hébergées avec le site.

Les écrans de démonstration sont dessinés en HTML et SVG. Utiliser les icônes du fichier
`icones.json` et les couleurs `--app-*` de la feuille. Les captures du guide montrent
l’application sur des données de démonstration. Conserver les proportions et offrir
l’accès au PNG en taille réelle. Signaler une interface en français sur une page anglaise.

## Typographie et mise en page

Inter sert aux titres, au texte et aux contrôles. Les deux graisses locales sont le romain et
le gras. JetBrains Mono distingue les commandes et les chemins. Les libellés de touches
s’écrivent en texte dans des éléments `kbd`. Les titres suivent la casse de la langue.
Les valeurs de référence, y compris les deux variantes sombres, se trouvent dans
[actifs/site.css](actifs/site.css).

- Le contenu est centré dans 1 312 px au maximum, marges comprises. La navigation reste en
  haut de l’écran. Sur une fenêtre étroite, son menu conserve le téléchargement et les langues.
- La fenêtre d’ouverture a un contour fin et une ombre diffuse. Le sélecteur d’état est
  indépendant de la barre d’outils illustrative. La vraie surface d’essai vient ensuite.
- Dans le guide, le sommaire défile indépendamment sur ordinateur. Le texte occupe au plus
  780 px. Les explications tiennent sur environ 70 caractères par ligne. Les étapes sont
  numérotées et les précautions viennent après l’action concernée.
- À 960 px et moins, le sommaire se replie au-dessus de la fiche. À 672 px et moins, chaque
  outil et sa touche précèdent directement son explication. Garder les mots et les touches
  lisibles à 320 px et laisser les longues commandes revenir à la ligne.

## Interaction et accessibilité

Les deux versions du billet se choisissent avec des boutons radio. Les rubriques du guide
utilisent les éléments natifs `details` et `summary`. Une fiche conserve une ancre stable
et ses liens fonctionnent avec ou sans script. Le raccourci ⌘ K ou Ctrl K place le focus dans
la recherche. Échap ferme l’image agrandie et rend la main au document. Le bouton
d’impression concerne la fiche courante.

Conserver le focus visible et le contraste des libellés dans les deux modes. Respecter la
préférence de réduction des mouvements. Le choix de thème est appliqué avant le chargement
de la feuille de style. La démonstration ne demande aucune autorisation de capture.
