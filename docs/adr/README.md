# Journal des décisions (ADR)

Index régénéré par `New-Adr.ps1`. Ne pas l'éditer à la main : il dériverait
du contenu réel, et un index faux coûte plus cher à relire que pas d'index.

| # | Titre | Statut | Date |
|---|---|---|---|
| [0002](0002-architecture.md) | Architecture du projet | proposé | 2026-11-18 |
| [0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md) | Licence MIT ou Apache-2.0, sans dépendance à copyleft fort | accepté | 2026-11-18 |
| [0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md) | Un cœur sans dépendance système, et un seul rendu des annotations | accepté | 2026-11-18 |
| [0005](0005-le-document-d-une-capture-annotee.md) | Le document d'une capture annotée : un JSON qui désigne son image et refuse l'inconnu | accepté, précisé par ADR 0007 | 2026-11-18 |
| [0006](0006-le-texte-des-annotations.md) | Le texte des annotations : une police embarquée, façonnée par harfrust et dessinée par le cœur | accepté | 2026-11-18 |
| [0007](0007-la-version-1-du-format-reste-ouverte.md) | La version 1 du format reste ouverte jusqu'au premier exécutable distribué | accepté | 2026-11-18 |
| [0008](0008-l-interface-s-ecrit-avec-egui.md) | L'interface s'écrit avec egui, sans attendre les essais du prototype | accepté | 2026-11-18 |
| [0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md) | Les icônes de l'interface se dessinent dans le code, et s'animent au survol | accepté, amendé par ADR 0063 (les icônes des boutons flottants, des images) et ADR 0067 (un jeu extérieur, sans geste au survol) | 2026-11-19 |
| [0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md) | La capture se fait dans l'application, par ScreenCaptureKit et Windows Graphics Capture | accepté, complété par ADR 0056 (nos propres fenêtres) | 2026-11-19 |
| [0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md) | La bibliothèque sur disque : l'image aplatie à la vue, l'original et le document à l'écart | accepté, complété par ADR 0045 (les projets) et ADR 0048 (le texte lu) | 2026-11-19 |
| [0012](0012-les-versions-de-developpement-pour-macos-se-signent-d-une-id.md) | Les versions de développement pour macOS se signent d'une identité stable | proposé, revu en partie par ADR 0044 (l'identifiant de l'essai) | 2026-11-19 |
| [0013](0013-la-capture-d-une-fenetre-se-decoupe-dans-l-ecran-fige.md) | La capture d'une fenêtre se découpe dans l'écran figé | proposé | 2026-11-19 |
| [0014](0014-supprimer-une-capture-ses-trois-fichiers-a-la-corbeille-l-or.md) | Supprimer une capture : ses trois fichiers à la corbeille, l'original d'abord | proposé, complété par ADR 0048 | 2026-11-19 |
| [0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md) | Une version se publie par un tag : le pipeline construit les trois systèmes et crée la release | accepté, complété par ADR 0047 (la signature sous Windows) et ADR 0081 (le lanceur d'ArtCraft) | 2026-11-19 |
| [0016](0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md) | Le site est fait de pages statiques construites sans dépendance et servies par le Caddy du homelab | proposé | 2026-11-19 |
| [0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md) | Le format passe en version 2, et un document s'écrit dans la plus ancienne version qui le contient | proposé | 2026-11-19 |
| [0018](0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md) | Le cadre est un champ du document fait de cinq éléments, posé après les annotations sans lire l'image | proposé | 2026-11-19 |
| [0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md) | La configuration de l'outil est un seul fichier JSON, logo compris, dans le dossier de configuration du système | proposé | 2026-11-19 |
| [0020](0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md) | Le filigrane est un tampon de sortie, posé par le cœur sur la capture, sous le cadre, jamais dans le document | proposé | 2026-11-19 |
| [0021](0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md) | L'application prend l'allure de chaque système, egui gardé | proposé, revu en partie par ADR 0058 (l'éditeur et la sélection) et ADR 0066 (toute l'application de nuit) | 2026-11-19 |
| [0022](0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md) | La pixelisation lit ce qu'elle couvre ; l'aplat et la mosaïque restent destructeurs | proposé | 2026-11-20 |
| [0023](0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md) | La zone d'un masque : rectangle, ellipse ou contour sur la grille des pixels, couverte par le centre des pixels | proposé | 2026-11-20 |
| [0024](0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md) | Sous macOS, le chrome est fait de contrôles AppKit, egui garde le contenu | proposé, revu en partie par ADR 0041 (la barre des réglages), ADR 0058 (la barre de l'éditeur) et ADR 0066 (la bibliothèque et l'accueil dessinés) | 2026-11-20 |
| [0025](0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md) | L'interface parle par des catalogues typés, et sa langue se décide au lancement | proposé | 2026-11-20 |
| [0026](0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md) | La mise à jour se fait dans l'application, par les outils du système, et prend au relancement | proposé | 2026-11-20 |
| [0027](0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md) | Les agents pilotent Capture-Craft par un skill qui appelle ccraft, pas par un serveur MCP | proposé | 2026-11-20 |
| [0028](0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md) | Une image dit sa densité dans son PNG, et l'image qui sort se réduit à 1× au choix | proposé | 2026-11-20 |
| [0029](0029-copier-pose-l-image-et-un-fichier-ecrit-pour-chaque-copie.md) | Copier pose l'image et un fichier, écrit pour chaque copie | proposé | 2026-11-20 |
| [0030](0030-la-vignette-est-une-carte-sa-fenetre-en-a-la-taille-le-syst.md) | La vignette est une carte : sa fenêtre en a la taille, le système en arrondit les coins et en porte l'ombre | proposé | 2026-11-20 |
| [0031](0031-une-fenetre-capturee-recoit-d-office-un-cadre-ses-coins-un-fo.md) | Une fenêtre capturée reçoit d'office un cadre : ses coins, un fond transparent, une ombre | proposé | 2026-11-20 |
| [0032](0032-le-cadre-pose-d-office-s-ecrit-dans-la-configuration-comme-un.md) | Le cadre posé d'office s'écrit dans la configuration comme un style de l'éditeur, et se dessine à chaque capture | proposé | 2026-11-20 |
| [0033](0033-chaque-vignette-est-une-fenetre-fille-retrouvee-par-son-titre.md) | Chaque vignette est une fenêtre fille, retrouvée par son titre ; la fenêtre principale tient la pile | proposé | 2026-11-20 |
| [0034](0034-la-fleche-courbe-passe-par-son-milieu-le-texte-encadre-a-son-fond-version-3.md) | La flèche courbe passe par son milieu, le texte encadré a son fond : la version 3 du format | proposé | 2026-11-21 |
| [0035](0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md) | Un préréglage est un raccourci, un mode et des actions, qui remplacent celles de chaque capture | proposé, complété par ADR 0043, amendé par ADR 0053 (la capture pour le presse-papiers), amendé par ADR 0060 (l'action `sur_l_ecran`) | 2026-11-21 |
| [0036](0036-une-capture-accolee-a-une-autre-fait-une-nouvelle-image-d-origine.md) | Une capture accolée à une autre fait une nouvelle image d'origine ; le format ne change pas | proposé | 2026-11-21 |
| [0037](0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md) | Le projecteur, la loupe, la bulle et le fond dégradé : la version 4 du format | proposé | 2026-11-21 |
| [0038](0038-chaque-image-epinglee-est-une-fenetre-fille-que-le-systeme-m.md) | Chaque image épinglée est une fenêtre fille que le système met en forme ; son menu est celui du système | proposé | 2026-11-21 |
| [0039](0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md) | Le texte se reconnaît par le moteur du système, les codes QR et l'ordre des lignes par le cœur | proposé | 2026-11-21 |
| [0040](0040-la-rotation-le-phylactere-le-lien-de-la-loupe-et-les-reperes.md) | La rotation, le phylactère, le lien de la loupe et les repères : la version 5 du format | proposé | 2026-11-21 |
| [0041](0041-la-barre-de-l-editeur-tient-sur-une-rangee-les-reglages-de-l.md) | La barre de l'éditeur tient sur une rangée : les réglages de l'outil en menus, les outils repliés faute de place | proposé, revu en partie par ADR 0058 (la forme de la barre, AppKit sous macOS), ADR 0065 (deux rangées) et ADR 0067 (les réglages à découvert) | 2026-11-21 |
| [0042](0042-le-tampon-contient-son-dessin-vectoriel-ou-bitmap-la-version.md) | Le tampon contient son dessin, vectoriel ou bitmap : la version 6 du format | proposé | 2026-11-29 |
| [0043](0043-le-menu-de-l-icone-lance-chaque-capture-et-chaque-prereglage.md) | Le menu de l'icône lance chaque capture et chaque préréglage ; un clic sur une capture récente la copie | proposé | 2026-12-01 |
| [0044](0044-la-version-d-essai-pour-macos-a-son-propre-identifiant-celui.md) | La version d'essai pour macOS a son propre identifiant, celui de la version publiée ne change pas | proposé | 2026-12-01 |
| [0045](0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md) | Un projet est un dossier de la bibliothèque, ses originaux restent sous .originaux | proposé | 2026-12-01 |
| [0046](0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md) | Un thème est un style par outil, dans la configuration ; l'ombre des annotations : les versions 7 | proposé | 2026-12-01 |
| [0047](0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md) | Les exécutables Windows se signent dans le pipeline du tag, au nom d'Yves, par un service de signature | proposé, amendé par l'ADR 0052 et l'ADR 0054 | 2026-12-01 |
| [0048](0048-le-texte-lu-dans-une-capture-se-garde-dans-un-fichier-a-cote.md) | Le texte lu dans une capture se garde dans un fichier à côté de son document ; le format ne change pas | proposé | 2026-12-01 |
| [0049](0049-le-masquage-assiste-propose-des-mots-entiers-que-le-coeur-re.md) | Le masquage assisté propose des mots entiers que le cœur reconnaît à leurs motifs dans la lecture du système | proposé | 2026-12-01 |
| [0050](0050-dans-la-selection-la-souris-prend-au-relache-le-clavier-a-en.md) | Dans la sélection, la souris prend au relâché, le clavier à Entrée ; F prend l'écran entier, W la fenêtre | proposé, complété par ADR 0058 (les poignées d'une zone posée), amendé par ADR 0060 (la zone prise s'annote sur place) et ADR 0064 (Espace déplace une zone) | 2026-12-01 |
| [0051](0051-un-mode-operatoire-s-exporte-en-un-dossier-markdown-ses-lege.md) | Un mode opératoire s'exporte en un dossier Markdown, ses légendes en texte, sans PDF ni DOCX | accepté | 2026-12-01 |
| [0052](0052-une-version-peut-partir-sans-signature-windows-si-elle-le-de.md) | Une version peut partir sans signature Windows, si elle le déclare pour elle seule | proposé | 2026-12-01 |
| [0053](0053-ctrl-tenue-la-capture-va-au-presse-papiers-seulement-sa-vign.md) | Ctrl tenue, la capture va au presse-papiers seulement ; sa vignette la garde en mémoire le temps d'un délai | proposé | 2026-12-08 |
| [0054](0054-sans-certificat-payant-chaque-version-declare-ses-executable.md) | Sans certificat payant, chaque version déclare ses exécutables Windows non signés | proposé | 2026-12-08 |
| [0055](0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md) | Les styles de flèche de CleanShot sont des réglages de l'éditeur ; l'élégante et le chevron, la version 9 du document | proposé | 2026-12-13 |
| [0056](0056-l-editeur-la-bibliotheque-et-les-reglages-se-capturent-comme.md) | L'éditeur, la bibliothèque et les réglages se capturent comme toute fenêtre | proposé | 2026-12-18 |
| [0057](0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md) | La capture sous Linux se fait sous Hyprland, qui mène nos fenêtres | proposé | 2026-12-19 |
| [0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md) | L'éditeur et la sélection ont la même forme sous les trois systèmes, les teintes du système | accepté, amendé par ADR 0060 (l'annotation sur l'écran figé), ADR 0063 (des icônes en couleurs), ADR 0064 (la barre contre la zone), ADR 0065 (un panneau de nuit) et ADR 0067 (la barre dans la tête de la fenêtre) | 2026-12-19 |
| [0059](0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md) | Le rognage est une zone gardée du document, posée après les masques | accepté | 2026-12-19 |
| [0060](0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md) | L'annotation se fait sur l'écran figé, et la capture n'en garde que la zone | accepté, amendé par ADR 0061 (un réglage écrit avant elle), ADR 0063 (des boutons opaques) et ADR 0064 (la barre contre la zone, Espace) | 2026-12-19 |
| [0061](0061-un-reglage-ecrit-avant-l-annotation-sur-l-ecran-ne-la-refuse.md) | Un réglage écrit avant l'annotation sur l'écran ne la refuse pas | accepté | 2026-12-19 |
| [0062](0062-les-boutons-flottants-sont-opaques-et-leurs-icones-en-couleu.md) | Les boutons flottants sont opaques, et leurs icônes en couleurs | remplacé par [ADR 0063](0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md) | 2026-12-19 |
| [0063](0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md) | Les icônes des boutons flottants sont des images d'objets en volume | remplacé par [ADR 0067](0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md), amendé avant lui par ADR 0065 | 2026-12-19 |
| [0064](0064-la-barre-se-tient-contre-la-zone-et-espace-tenu-la-deplace.md) | La barre se tient contre la zone, et Espace tenu déplace la zone | accepté | 2026-12-20 |
| [0065](0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md) | Les contrôles flottants sont un panneau de nuit à tuiles teintées, dans les deux thèmes | accepté, étendu par ADR 0066 (toute l'application), amendé par ADR 0067 (ni tuile ni teinte au repos) | 2026-12-20 |
| [0066](0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md) | Toute l'application est de nuit, et egui dessine ses fenêtres sous les trois systèmes | accepté, amendé par ADR 0067 (la tête de l'éditeur, l'accueil) | 2026-12-20 |
| [0067](0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md) | L'application suit RelyoHub à la lettre : des icônes au trait, la couleur pour ce qui est choisi | accepté | 2026-12-20 |
| [0068](0068-profils-et-barre-adaptative.md) | Profils d’annotation et place de la barre | retenu pour essai | 2026-12-20 |
| [0069](0069-controle-du-partage.md) | Vérification du partage et session confidentielle | retenu pour essai | 2026-12-20 |
| [0070](0070-comparaisons-et-essais-visuels.md) | Comparaisons et essais visuels | retenu pour essai | 2026-12-20 |
| [0071](0071-revisions-de-guides.md) | Stockage privé et approbation des guides | retenu pour essai | 2026-12-20 |
| [0072](0072-illustrations.md) | L’illustration autonome ne reprend aucun pixel de la capture | retenu pour essai | 2026-12-21 |
| [0073](0073-maquettes.md) | Une proposition graphique reste distincte de l’observation | retenu pour essai | 2026-12-21 |
| [0074](0074-defilement.md) | Un pixel défilant garde sa position et sa prise | retenu pour essai | 2026-12-21 |
| [0075](0075-mesures.md) | Mesurer dans les coordonnées de la prise protégée | retenu pour essai | 2026-12-21 |
| [0076](0076-studio.md) | Une composition privée lie des rendus protégés et leurs versions | retenu pour essai | 2026-12-21 |
| [0077](0077-catalogue-prive.md) | Séparer le classement privé de l’index reconstructible | retenu pour essai | 2026-12-21 |
| [0078](0078-espaces-et-objets.md) | Les propriétés suivent le document, les panneaux suivent l’écran | retenu pour essai | 2026-12-21 |
| [0079](0079-recette.md) | Mesurer sur deux vues figées et indépendantes du bureau | retenu pour essai | 2026-12-21 |
| [0080](0080-un-arret-imprevu-s-ecrit-sur-la-machine-et-l-application-se.md) | Un arrêt imprévu s'écrit sur la machine et l'application se relance | proposé | 2026-12-24 |
| [0081](0081-le-lanceur-d-artcraft-recoit-ses-paquets-refaits-de-gitlab.md) | Le lanceur d'ArtCraft reçoit ses propres paquets, refaits de ceux de GitLab | proposé | 2026-12-24 |
| [0082](0082-les-modeles-d-un-projet-se-rangent-a-cote-du-registre-au-f.md) | Les modèles d'un projet se rangent à côté du registre, au format du Studio | proposé | 2026-12-24 |
| [0083](0083-une-langue-montre-sa-propre-capture-dans-l-etape-du-guide.md) | Une langue montre sa propre capture dans l'étape du guide | proposé | 2026-12-25 |
| [0084](0084-le-titre-traduit-appartient-au-guide-et-ne-ferme-pas-l-expor.md) | Le titre traduit appartient au guide, et ne ferme pas l'export | proposé | 2026-12-30 |
| [0086](0086-un-enregistrement-s-encode-par-nous-et-se-range-en-un-seul-f.md) | Un enregistrement s'encode par nous et se range en un seul fichier | proposé | 2026-12-31 |

<!-- Dernier numéro attribué : 86 -->
