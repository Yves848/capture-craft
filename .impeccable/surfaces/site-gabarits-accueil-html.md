---
version: 1
slug: "site-gabarits-accueil-html"
primary_target: "site/gabarits/accueil.html"
related_targets: ["site/gabarits/guide.html","site/gabarits/telecharger.html","site/gabarits/page.html","site/gabarits/fragments/symboles.html","site/actifs/site.css","site/actifs/site.js"]
---

# Le site : brief de surface

**Portée :** le site public de Capture-Craft (`site/`), issues #12 puis #52. L'accueil est en
mode Persuade ; le guide en mode Read ; la page Télécharger en mode Persuade, au service d'une
action honnête. Français (source) et anglais ; une langue de plus = un fichier de traductions.

**Décisions d'Yves.** Le 2026-11-19 (#12) : français et anglais ; adresse
capture-craft.yg-devworks.com, servie par le Caddy du homelab ; téléchargement par les
archives de la version publiée et par les sources (ADR 0015). Le 2026-11-27 (#52) : « Refonte
complète Hallmark », un nouveau monde remplace « La notice » et le contenu, les liens et les
contraintes restent ; « Écrans dessinés », l'éditeur 0.9 et ses outils redessinés aux
couleurs de l'application, sans vraie capture.

**Visiteurs :** analystes, développeurs, architectes sous macOS et Windows qui capturent
chaque semaine (preuve de ticket, mode opératoire, document, référence). Ils doivent croire
qu'un seul outil fait le même geste partout et garde tout en fichiers chez eux. Action :
télécharger la version publiée pour leur système ; secondaires : suivre les versions (flux
Atom, sans compte), lire le guide, construire depuis les sources.

**Contraintes :** aucune promesse de fonction absente (l'état réel se lit dans « Qu'est-ce
qui est fait, à l'essai, prévu ? ») ; Linux a l'éditeur, pas la capture, et le site le dit ;
les boutons ne mènent qu'aux archives de la version de `site.json` ; CSP stricte (aucun script
ni style en ligne, aucun attribut `style`) ; aucun code tiers ; pas de tiret cadratin visible.

## Direction contract

THESIS : le site montre l'outil au travail, dans un atelier bien réglé. Il refuse la page de
catégorie (titre centré, capture flottante sur un dégradé, grille de fonctions) et la notice
imprimée qui l'a précédé : chaque section répond à une question que le visiteur se pose.

OWN-WORLD : le thème Cobalt de Hallmark. Papier blanc froid, filets fins, encre bleu-noir, un
seul bleu, celui de l'icône, pour l'action et l'outil en cours. Touches de clavier qui
s'enfoncent pour les actions, coins coupés pour les surfaces, panneaux graphite pour le code
et l'arborescence. Familjen Grotesk pour les titres, IBM Plex Sans pour le texte, JetBrains
Mono pour ce que la machine écrit (noms de fichiers, tailles, code). Un champ de signes ASCII
derrière l'ouverture et la page Télécharger, qui s'écarte du texte et suit le pointeur d'une
loupe. Les écrans de l'application sont dessinés dans sa propre palette.

STORY : le visiteur reconnaît l'éditeur et une capture de ticket annotée, voit qu'un seul
outil fait le même geste sur Mac et sur PC, suit le raccourci de l'écran figé à la
bibliothèque, essaie les outils un à un puis à la main, comprend que tout reste en fichiers
chez lui, et repart avec l'archive de son système.

FIRST VIEWPORT : un bandeau (pages à gauche, marque au centre, langues à droite). À gauche,
le titre en deux lignes, une phrase, deux touches de téléchargement (le système du visiteur
en premier), la version et la note Linux. À droite, l'éditeur 0.9 entier : sa rangée de
quatorze outils, la capture d'un ticket sous le projecteur, la loupe reliée à la roue qui
tourne, la bulle « Rien ne se passe », deux étapes numérotées, l'adresse masquée en mosaïque.

FORM : shape conversational-faq, thème Cobalt (tirage 2/3). Interaction signature : la
chaîne, épinglée à côté de ses cinq étapes, qui change d'état à chaque étape (écran figé,
zone, vignette, éditeur, bibliothèque). Le mouvement est bref et sert l'état : les touches
s'enfoncent, les couches de la chaîne se relaient en fondu court, rien ne glisse pour
décorer.

FINISH : sloplint de Hallmark sans FAIL ni REFLEX ouvert, relecture finale dans un contexte
neuf, DESIGN.md réécrit depuis le site livré.

## Écarts tranchés à la construction

Du 2026-11-19 (#12), ce qui tient encore :

- **L'index des étapes n'entre pas dans l'en-tête.** L'en-tête porte les trois parties du
  site, qui sont la demande de l'issue #12.

Du 2026-11-27 (#52) :

- **ScrollCraft est retiré.** La chaîne s'épingle en CSS (`position: sticky`) et suit le
  défilement par `IntersectionObserver` ; le site ne copie plus de code tiers (suite de
  l'ADR 0016).
- **Sous 60 rem, la chaîne ne s'épingle pas.** La scène montre l'éditeur annoté, et les cinq
  étapes se lisent à la suite : une scène épinglée sur un téléphone cacherait le texte.
- **Le guide et Télécharger gardent une tête courte.** Ce sont des pages d'outil, dont le
  premier écran est le sommaire du guide ou les trois archives (dérogations 44c et 79 du
  tampon de `site.css`).
