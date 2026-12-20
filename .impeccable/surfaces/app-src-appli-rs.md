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
claviers AZERTY, les mêmes fonctions et la même forme sous macOS, Windows et Linux
(ADR 0066).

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

**Issue #89 (2026-12-20) :** toute l'application est de nuit, et l'éditeur avec elle
([ADR 0066](../../docs/adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md)). Essayée, elle
gardait « l'impression d'un visuel bon marché » : sur un écran à un pixel par point, des objets en
volume et des tuiles teintées ne font que des taches. Sur deux maquettes à taille réelle, Yves a choisi
« RelyoHub à la lettre »
([ADR 0067](../../docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md)) : icônes au trait
d'un seul gris, sans fond ; un bleu plein pour ce qui est choisi ; une barre dans la tête de la fenêtre ;
les réglages de l'outil à découvert, sur la toile. Le contrat ci-dessous en tient compte : il remplace
l'habillage par système (#16), les pastilles et le pointillé de l'éditeur (#83), les objets en volume et
les tuiles (#87), et le geste des icônes (#7).

## Direction contract

THESIS — Le standard des éditeurs d'annotation, joué franchement au niveau de CleanShot X :
une barre d'icônes, une barre de réglages qui suit l'outil, la capture posée sur une toile
qui s'efface. Refuse l'interface egui par défaut — boutons texte sur deux rangées, gris
uniformes, la toile de la couleur du chrome.

OWN-WORLD — La nuit de RelyoHub, la même sous les trois systèmes : un fond bleu nuit en dégradé, une
toile plus sombre qui s'y creuse, des icônes au trait de Fluent, d'un seul gris clair, posées sur des
pixels entiers. La couleur est à la capture, et à ce qui est choisi. Le système garde sa police, ses
tailles de texte, ses dialogues et sa barre de titre ; son accent cerne l'annotation choisie et la zone
qu'on recadre. Ce qui reste à Capture-Craft : les échantillons de style, dessinés dans le code, qui
montrent la valeur qu'ils règlent ; Copier qui répond par une coche.

STORY — On ouvre ou on colle une capture, on prend un outil d'une lettre ou d'un clic, on
annote, on copie l'image annotée et on la colle dans le ticket.

FIRST VIEWPORT — Une barre de 52 dans la tête de la fenêtre, qui est aussi la barre de titre sous macOS :
à gauche le tiroir de la bibliothèque et Ouvrir ; au milieu les seize outils, par familles ; à droite
Annuler et Rétablir, Exporter, puis « Copier », seul plein, et son chevron (Enregistrer, Copier et
fermer). Faute de place, « Copier » perd son nom, puis les outils se replient. En haut de la toile, un
panneau de 44 porte les réglages de l'outil en main, à découvert tant qu'ils tiennent : style,
couleurs, taille, thème. Toile plus sombre que le chrome, capture centrée, cernée d'un filet clair, avec
une ombre douce. Au bas, une rangée de 44 sans pastille : ce qu'on regarde, ses dimensions, ses
annotations, ce qui n'est pas enregistré ; à droite les règles, la grille, l'aimant et l'échelle. Les
messages passent dans un bandeau flottant en bas de la toile.

FORM — Le canon de la catégorie, choisi par Yves contre le tirage ; position : sortie
permanente, hors liste. seed:c68becdcf28fd0dd. Geste signature : Copier, une
fois l'image copiée, change son icône en coche. Au survol, une icône s'éclaircit et ne bouge pas.

FINISH — unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
