---
version: 1
slug: "app-src-appli-rs"
primary_target: "app/src/appli.rs"
related_targets: []
---

# L'éditeur — brief de surface

**Portée :** la fenêtre de l'éditeur (`app/`), mode Operate. Tâche : ouvrir une capture,
l'annoter à la souris et au clavier, la sortir (copier, exporter) ou l'enregistrer.
Fréquence : plusieurs fois par semaine, souvent en quelques secondes pour une preuve de
ticket. Contraintes : egui (ADR 0008), un seul rendu des annotations — celui du cœur —,
claviers AZERTY, les mêmes fonctions sur macOS et Windows, dans l'allure de chacun
(ADR 0021).

**Décisions d'Yves (2026-11-19, issue #7) :** icônes dessinées dans le code, animées au
survol ; structure « barre unique + réglages » ; pas de maquette, directement l'app ;
direction visuelle : le standard de la catégorie, au niveau de CleanShot X.

**Décisions d'Yves (2026-11-19, issue #16) :** un aspect vraiment natif sur chaque système,
qui en reprend les codes exacts ; l'accent est celui du système ; les icônes dessinées
restent. Le contrat ci-dessous en tient compte : la forme de la catégorie reste, son
habillage devient celui du système.

**Issue #83 (2026-12-19), validée par Yves sur le Mac :** la référence devient l'outil de capture
d'Omarchy. L'éditeur a la même forme sous les trois systèmes : boutons séparés sur une toile
sans bande, « Copier » seul plein de l'accent, pointillé autour de l'image, état et messages en
pastilles ([ADR 0058](../../docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)).
Elle remplace ci-dessous l'habillage par système et les mesures de FIRST VIEWPORT ; la forme de
la catégorie, les icônes et leur geste restent. À sa demande, l'éditeur recadre aussi, par des
poignées ([ADR 0059](../../docs/adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md)).

**Issue #83, après son essai (2026-12-19) :** l'annotation se fait « comme si » l'on était sur
l'écran d'origine, les contrôles en surimpression translucide. L'éditeur a donc deux surfaces :
l'écran figé, juste après le tracé, et la fenêtre, pour une capture rouverte
([ADR 0060](../../docs/adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)). La première ne porte
que ce qui sert à finir : épingler, copier, enregistrer, fermer.

**Issue #87 (2026-12-19) :** la superposition est très bien, les boutons sont ternes. Ils sont
désormais opaques. Une première version, teintée et dessinée dans le code, a été refusée : « cheap ».
Yves a choisi, sur trois maquettes, des images d'objets en volume sur des boutons neutres
([ADR 0063](../../docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md)).

**Issue #87, la forme des boutons (2026-12-20) :** le bouton, resté un carré cerné d'un filet, « fait
vraiment application bon marché » ; la référence est RelyoHub. Sur trois maquettes, Yves a choisi le
panneau de nuit à tuiles teintées, avec les mêmes icônes
([ADR 0065](../../docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md)). Il remplace
les boutons neutres, et vaut dans les deux thèmes.

## Direction contract

THESIS — Le standard des éditeurs d'annotation, joué franchement au niveau de CleanShot X :
une barre d'icônes, une barre de réglages qui suit l'outil, la capture posée sur une toile
qui s'efface. Refuse l'interface egui par défaut — boutons texte sur deux rangées, gris
uniformes, la toile de la couleur du chrome.

OWN-WORLD — Le monde du système qui fait tourner l'application, dans son thème : macOS 26
(barre de titre fondue, capsules de verre, outil en main sur une pastille grise, SF Pro
13), Windows 11 (Fluent 2, Segoe UI Variable 14, coins de 4, l'accent sur l'outil coché),
GNOME (libadwaita, boutons plats de 34, coins de 6). L'accent est celui des réglages du
système, son encre recalculée pour rester lisible. Ce qui reste à Capture-Craft : les
icônes au trait de 1,5 px sur une grille de 20, bouts ronds, et leur geste ; Copier qui
répond par une coche.

STORY — On ouvre ou on colle une capture, on prend un outil d'une lettre ou d'un clic, on
annote, on copie l'image annotée et on la colle dans le ticket.

FIRST VIEWPORT — Rangée 1 (52 macOS, 48 Windows, 47 GNOME) : à gauche le tiroir de la
bibliothèque, Ouvrir et Enregistrer, Annuler et Rétablir, en groupes ; au centre les onze
outils en groupe ; à droite Exporter et « Copier », l'action principale à l'accent du
système. Rangée 2 (36 macOS, 40 ailleurs) : nom de l'outil et sa touche, sept pastilles de couleur, trois traits
d'épaisseur, le motif du masque quand il sert, Supprimer quand une annotation est choisie.
Toile plus sombre (ou plus claire) que le chrome, capture centrée avec une ombre douce.
Barre d'état (26, 28, 30) : nom, dimensions, annotations, état d'enregistrement. Les messages
passent dans un bandeau flottant en bas de la toile.

FORM — Le canon de la catégorie, choisi par Yves contre le tirage ; position : sortie
permanente, hors liste. seed:c68becdcf28fd0dd. Geste signature : au survol, chaque icône
fait le geste de son outil (la flèche s'allonge, le rectangle s'étire, le masque se
pixellise), 180 ms, sortie douce.

FINISH — unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
