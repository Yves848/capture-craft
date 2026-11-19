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
claviers AZERTY, macOS et Windows à l'identique.

**Décisions d'Yves (2026-11-19, issue #7) :** icônes dessinées dans le code, animées au
survol ; structure « barre unique + réglages » ; pas de maquette, directement l'app ;
direction visuelle : le standard de la catégorie, au niveau de CleanShot X.

## Direction contract

THESIS — Le standard des éditeurs d'annotation, joué franchement au niveau de CleanShot X :
une barre d'icônes, une barre de réglages qui suit l'outil, la capture posée sur une toile
qui s'efface. Refuse l'interface egui par défaut — boutons texte sur deux rangées, gris
uniformes, la toile de la couleur du chrome.

OWN-WORLD — Chrome neutre qui suit le thème du système, clair ou sombre ; gris de macOS,
séparateurs d'un pixel. Un seul accent, un bleu plus sombre que le bleu système pour
qu'un texte blanc s'y lise à 4,5:1, pour l'outil en main, la sélection et l'action
principale. Pastilles arrondies (7 px) pour l'actif. Icônes au trait
de 1,5 px sur une grille de 20, bouts ronds, une seule famille. Inter, 13 px.

STORY — On ouvre ou on colle une capture, on prend un outil d'une lettre ou d'un clic, on
annote, on copie l'image annotée et on la colle dans le ticket.

FIRST VIEWPORT — Rangée 1, 46 px : à gauche Ouvrir, Enregistrer, puis Annuler, Rétablir ;
au centre les neuf outils en groupe ; à droite Exporter et « Copier », bouton plein bleu.
Rangée 2, 36 px : nom de l'outil et sa touche, sept pastilles de couleur, trois traits
d'épaisseur, le motif du masque quand il sert, Supprimer quand une annotation est choisie.
Toile plus sombre (ou plus claire) que le chrome, capture centrée avec une ombre douce.
Barre d'état, 26 px : nom, dimensions, annotations, état d'enregistrement. Les messages
passent dans un bandeau flottant en bas de la toile.

FORM — Le canon de la catégorie, choisi par Yves contre le tirage ; position : sortie
permanente, hors liste. seed:c68becdcf28fd0dd. Geste signature : au survol, chaque icône
fait le geste de son outil (la flèche s'allonge, le rectangle s'étire, le masque se
pixellise), 180 ms, sortie douce.

FINISH — unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
