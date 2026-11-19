---
version: 1
slug: "site-gabarits-accueil-html"
primary_target: "site/gabarits/accueil.html"
related_targets: ["site/gabarits/guide.html","site/gabarits/telecharger.html","site/gabarits/page.html","site/gabarits/fragments/symboles.html","site/actifs/site.css","site/actifs/site.js"]
---

# Le site — brief de surface

**Portée :** le site public de Capture-Craft (`site/`), issue #12. L'accueil est en mode
Persuade ; le guide en mode Read ; la page Télécharger en mode Persuade, au service d'une
action honnête. Multilingue dès le départ : français (source) et anglais à la mise en ligne,
une langue de plus = un fichier de traductions.

**Décisions d'Yves (2026-11-19, issue #12) :** téléchargement = « pas encore publié » +
construction depuis les sources (aucun tag de version n'est posé ; ADR 0015) ; français et anglais ;
adresse capture-craft.yg-devworks.com, servie par le Caddy du homelab ; moment fort = la
capture jouée au défilement, puis l'essai à la main ; monde visuel = « La notice » (tirage).

**Visiteurs :** analystes, développeurs, architectes sous macOS et Windows qui capturent
chaque semaine (preuve de ticket, mode opératoire, document, référence). Ils doivent croire
qu'un seul outil fait le même geste partout et garde tout en fichiers chez eux. Action :
suivre la première version (flux Atom des étiquettes GitLab, sans compte) ; secondaire :
lire le guide, construire depuis les sources.

**Contraintes :** aucune promesse de fonction absente (texte reconnu, préréglages, épingles :
prévus, pas faits) ; l'interface de l'application est en français seulement, la version
anglaise du site le dit ; aucun binaire public ; CSP stricte (aucun script ni style en
ligne) ; pas de tiret cadratin visible.

## Direction contract

THESIS — Le site est la notice de Capture-Craft : un mode opératoire imprimé, numéroté,
annoté avec les outils mêmes de l'application. Il refuse la page de catégorie : titre
centré, grande capture flottante sur dégradé, grille de fonctions.

OWN-WORLD — Papier blanc franc, encre bleu-noir, le bleu de l'icône en aplats qui
possèdent des régions entières (couverture, plaque de téléchargement), jaune d'annotation
pour flèches et surligneur, rouge seulement pour « jamais ». Dessin au trait d'imprimé
technique (trait rond, grille de 20 des icônes de l'app), pastilles d'étape pleines,
lignes de renvoi fines, cadres de sélection à quatre coins, touches dessinées. Archivo
large et grasse pour les titres, Archivo pour le texte, mono système pour touches et
chemins.

STORY — Le visiteur se reconnaît, voit qu'un seul outil fait le même geste sur Mac et sur
PC, regarde la chaîne se jouer puis la refait de sa main, comprend que tout reste en
fichiers chez lui, et repart en suivant la première version.

FIRST VIEWPORT — La couverture de la notice, aplat bleu plein cadre. Un bureau dessiné au
trait blanc le remplit ; quatre coins de sélection blancs encadrent le titre (Archivo
large, deux lignes) et sa phrase, la cote en pixels sur le bord du cadre ; la flèche jaune
de l'icône y entre. En bas à droite, la vignette blanche de l'app porte l'action « Suivre
la première version » et « Lire le guide ». En haut, le cartouche (icône, nom, Guide,
Télécharger, langues FR · EN) ; l'index des étapes vit dans la marge, avec la procédure. Pastilles 1-2-3 et renvois nomment raccourci, zone,
vignette. Trois plans bougent à des vitesses distinctes.

FORM — La notice (mode opératoire imprimé), cinquième de ma liste ordonnée ; seed:a3b175ab374d9937.
Interaction signature : le défilement fige l'écran, net, sans fondu ; la zone se trace
avec sa cote réelle, se fait annoter (flèche, cadre, masque en mosaïque), file dans la
bibliothèque ; puis le visiteur trace et annote lui-même. Grammaire du mouvement : les
étapes claquent d'un cran, dépassent et se posent ; rien ne glisse mollement.
Relèvements : chaque étape a un numéro qui est son adresse (télétexte) ; pied de page en
bloc de mentions dense et honnête (affiche) ; gel net (chambre noire) ; mouvement d'un
cran (volet) ; provenance sur chaque capture montrée (courtepointe).

FINISH — unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

## Écarts tranchés à la construction (2026-11-19)

Relevés par la relecture finale, et tranchés contre le contrat initial :

- **La ligne de renvoi qui traversait la page (Versailles) est abandonnée.** À 390 px, la
  gouttière fait 16 px : un trait continu y passerait sur le texte. Sur ordinateur, il
  couperait la composition de la couverture et les aplats bleus. Le fil de la procédure est
  tenu par l'index de la marge, qui paraît avec la chaîne et l'essai.
- **L'index des étapes n'entre pas dans l'en-tête.** L'en-tête porte les trois parties du
  site, qui sont la demande de l'issue #12 (présentation, guide, téléchargement). Six
  pastilles de plus n'y tiennent pas à 390 px sans en chasser une.
- **La version 0.1.0 est sortie le jour même (2026-11-19).** L'état « pas encore publié »
  décidé par Yves n'a plus d'objet : la vignette et la plaque mènent à Télécharger, la plaque
  dit la version publiée, et Suivre les versions passe au second rang. L'état « À l'essai »
  reste : la version publique est celle des essais.
- **La chaîne reste une miniature sur téléphone.** Grossir l'écran rognerait l'éditeur et la
  bibliothèque, qui sont le contenu des étapes 4 et 5.
