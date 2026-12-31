# Journal des modifications

Format [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions selon
[SemVer](https://semver.org/lang/fr/).

## [Non publié]

## [1.2.0] — 2026-12-31

Capture-Craft 1.2.0 enregistre une région de l’écran en GIF animé ou en vidéo, avec le son du
bureau si tu le veux. Un guide traduit porte aussi son titre dans chaque langue.

Les documents et réglages existants se lisent sans changement. La 1.1.0 refuse un guide au titre
traduit. Sous Linux, enregistrer demande Hyprland. L’enregistrement a été essayé sur un Mac, et
sous Windows 11 et Hyprland dans des machines virtuelles. Sur un Windows sans carte graphique, la
sélection ne s’ouvre pas, comme dans la 1.1.0 (#319). Les exécutables Windows sont non signés.

### Ajouté

- **Capture** : une région de l’écran s’enregistre en GIF animé (**G**) ou en vidéo MP4 (**V**)
  depuis la sélection. La vidéo n’a pas de limite de durée et prend, au choix, le son du bureau.
  Le contour et les commandes restent hors du fichier. La bibliothèque réunit ces fichiers dans
  sa vue **Enregistrements** ([manuel](docs/enregistrement.md), #317).
- **Guides** : le titre se traduit dans l’atelier de traduction et sort traduit dans les
  exports. Un titre non traduit est signalé avant l’export, et celui d’origine sert. Une version
  plus ancienne de l’application refuse un guide au titre traduit
  ([manuel](docs/guides.md#décliner-une-étape-dans-plusieurs-langues), #307).

## [1.1.0] — 2026-12-25

Capture-Craft 1.1.0 range les modèles du Studio par projet et laisse un guide montrer une
capture propre à chaque langue. Elle corrige surtout les fonctions arrivées avec la 1.0.0 :
capture en défilant, guides, retouches, Studio, mesures et bibliothèque. Un travail en cours
ne se perd plus à la fermeture sans que l’application le demande.

Les documents et réglages existants se lisent sans changement. La 1.0.2 refuse trois fichiers
de la 1.1.0 : un guide où une langue a sa propre capture, une copie retouchée dont tu as réécrit
la liste des changements, et les préréglages d’illustration une fois l’un d’eux modifié. Les
exécutables Windows sont non signés.

### Ajouté

- **Studio** : l’onglet Charte range les modèles de chaque projet, avec vignette, nom et
  catégorie. Ils se renomment, se dupliquent, se modifient et donnent une nouvelle
  composition. Modifier un modèle ne change pas les visuels déjà validés
  ([manuel](docs/studio.md#modèles-du-projet), #147).
- **Guides** : une langue peut montrer sa propre capture, sans étape de plus. Une version plus
  ancienne de l’application refuse un guide qui s’en sert
  ([manuel](docs/guides.md#décliner-une-étape-dans-plusieurs-langues), #119).

### Corrigé

- **Pièce jointe pour Jira** : la description s’affiche telle que saisie. Avant,
  `{code}`, `!image!` ou `*mot*` étaient interprétés par Jira et pouvaient cacher
  la capture ([manuel](docs/diffusion.md#déposer-et-joindre), #270).
- Une adresse web dans la description d’un ticket GitLab, GitHub ou Jira garde un
  lien valide. Des espaces en tête ne la transforment plus en bloc de code (#270).
- Le classement de la bibliothèque n’est plus refusé par moments quand
  Capture-Craft lance un autre programme, comme la lecture du texte, pendant
  une écriture (#270). Sous Windows, il se retente quand un antivirus relit le
  fichier à cet instant.
- **Partage protégé** : les règles du profil valent aussi pour **Enregistrer
  sous…**, **Enregistrer** et **Épingler** depuis une vignette, et pour l’épingle
  d’un fichier ou du presse-papiers. En Confidentiel, détourer un tampon
  n’écrit plus rien sur le disque. Une illustration à revoir ne sort plus
  par une vignette, ni par un tampon (#94, #95).
- **Actualiser la capture** et **Mode opératoire** refusent une capture de la bibliothèque
  tant que son illustration reste à revoir, ou que le profil arrête son masque pixelisé
  (#94, #95).
- **Arrêt imprévu** : si la carte graphique se perd, Capture-Craft se relance et
  l’accueil le dit. La cause s’écrit dans `incidents.log`, à côté de la
  configuration, et reste sur la machine (#85).
- Sous Windows, l’écran figé ne descend plus d’un pixel et sa dernière ligne se
  voit (#84).
- Sous Linux, le pointeur n’entre plus dans la capture d’un écran virtuel, et
  la zone s’annote dès son ouverture, sans attendre un mouvement de souris (#242).
- `ccraft` enregistre sur un volume réseau monté sur un Mac, même s’il refuse
  l’écriture forcée jusqu’au disque (#81).
- Le détourage d’un tampon prend le bon morceau sur l’écran figé et sur une
  capture recadrée.
- Ancré en bas, le panneau Objets se redimensionne même avec un objet caché ou
  verrouillé (#165).
- **Données d’exemple** : une personne déjà remplacée l’est aussi sous son
  identifiant ou avec son nom en premier. Adresses, téléphones et noms belges se
  relèvent mieux, et le remplacement garde la graisse du texte (#243, #246, #247, #249).
- **Répercuter une correction** ne réécrit que les mots changés. Une image en note
  de bas de page est retrouvée, et un fichier encore lié ne se retire plus.
  `ccraft diffusion actualiser --texte` décrit une image sans texte alternatif
  (#271, #273, #274, #275, #278).
- **Faire relire** : une arobase dans un avis ne prévient plus personne, et les
  flèches parcourent l’image agrandie (#257, #266).
- **Extraire** : une valeur coupée par un masque demande une relecture au lieu de
  sortir comme complète. Journaux et Données confondent moins les traces, chemins,
  tickets et couleurs (#170, #172, #173, #178).
- Un nombre négatif reste un nombre en CSV et TSV (#179).
- **Raccourcir** ne propose que des bandes vides ou répétées au pixel près, et
  reconnaît les alertes au pluriel, sans accent ou en `…Exception` (#196, #198).
- **Recette graphique** : la règle Mobile exige des densités identiques. Le ticket
  s’écrit pour GitLab, GitHub ou Jira (#185, #190). Une règle choisie se corrige sur
  place, sans la retirer, et l’historique dit l’heure en clair (#187, #191).
- **Saisir l’instant** : chaque endroit qui change a son cadre, une série affiche
  « 2 / 5 », et la saisie continue quand un message s’efface. Une capture refusée ou
  un dossier déjà pris s’expliquent dans ta langue (#207, #209, #213, #214, #215, #227).
- **Démo courte** et **Montrer en direct** : le poids s’écrit avec une virgule, et
  le choix actif se lit (#225, #231).
- **Guides** : les ajouts faits dans le README restent d’une révision à l’autre, et les
  liens vers une étape déplacée la suivent ou se signalent. Le numéro dessiné et le nom
  d’une étape suivent l’ordre du guide. Une capture abîmée ne bloque plus le brouillon
  (#103, #105, #106, #109, #110).
- **Actualiser la capture** montre Avant et Après en grand et dit ce qui manque. Une
  capture à 1× se compare à la même à 2×, dans les deux sens (#99, #103, #104).
- **Enregistreur de procédure** : un geste dont la prise a manqué est gardé, le double
  clic est accepté, et **Utiliser ce message** reprend le message lu (#109, #110, #111).
- **Exporter…** s’ouvre même si le dernier dossier a disparu.
- **Masquage assisté** : sur une grande image, une adresse, un jeton ou un IBAN à
  cheval sur deux zones de lecture est couvert en entier (#134).
- **Capture en défilant** : les marges blanches n’empêchent plus l’assemblage, et une
  vue blanche ne se colle plus au mauvais endroit. Revenir en arrière ne passe plus
  pour une modification (#129, #130, #131).
- La carte du défilement numérote les vues, hachure les trous et dit où aller. Une
  zone qui ne défile pas et une page sans fin s’annoncent (#130, #131, #132, #135).
- Une capture très haute ou très large s’affiche dans l’éditeur, au lieu d’une roue sans
  fin. La carte des prises reste lisible, et visible pendant un raccord (#133).
- Avec un trou, **Garder la partie complète** termine sans annuler vue par vue. Après un
  grand saut, un seul **Reprendre** suffit (#131).
- Les limites de taille et de mémoire se disent avant d’être atteintes, avec la sortie
  possible (#133, #135).
- **Pages** d’une capture en défilant : elles tiennent dans la petite fenêtre, gardent la
  lecture et les coupures, et comptent les pages écrites. Disque plein, dossier protégé et
  dossier déjà là ont chacun leur message (#134, #135).
- Sous Hyprland, le panneau du défilement a un fond et ne bloque plus une fenêtre en plein
  écran, sauf s’il couvre la zone tracée (#129, #132).
- **Contrôle d’une maquette** : une page vide ou défilée n’est plus déclarée conforme, et
  `ccraft maquette controle` rend alors le code 3 (#127).
- **Retoucher une copie** : un libellé s’estime sur le texte réel, l’alignement va aussi
  en hauteur et sur un composant. Le ticket et le commentaire sont proposés dans la
  langue de l’interface. Une maquette se rouvre après un changement de masque, à
  valider de nouveau (#27, #124, #125, #126, #127, #128).
- **Retoucher une copie** : `Suppr` retire le composant, et **Annuler** le rend, comme une
  variante retirée. Un bouton emporte tout son bord, la copie se pose à côté, et une
  retouche posée sur un élément resté en place se signale avant l’accord (#123, #124).
- **Fond uni** repeint le bouton, ni ses coins ni son icône, et un nouveau libellé les garde
  aussi. Une apparence déjà validée est à valider de nouveau (#124, #125).
- Une retouche refusée ne cache plus les autres. Deux variantes se comparent par leur nom,
  et une image qui a son document y renvoie (#123, #125, #127).
- **Bibliothèque** : une suppression interrompue se reprend, et une capture annotée peut
  aller à la corbeille. Le bilan dit ce qui retient chaque capture. Un lien vers un
  document disparu se retire, une version conservée se libère (#156, #157).
- Des règles de classement qui se contredisent sont nommées, à l’écran, à la prise et
  dans `ccraft`. Le pied compte les captures affichées dès qu’un filtre est actif, et
  `ccraft bibliotheque doublons` ne manque plus deux fichiers identiques (#153, #154, #159).
- Les usages d’une capture paraissent dès qu’un guide ou une composition s’enregistre, sans
  redémarrer. Le nettoyage dit qu’une capture est épinglée (#156, #157).
- **Images proches** : un PNG local se nomme et se compare à un résultat, avec leur
  ressemblance. Il n’entre pas dans la bibliothèque (#155).
- Rien ne se perd plus sans un mot : une saisie de **Classer** attend d’être appliquée, une
  composition modifiée ou une saisie retiennent la fermeture et **Quitter**, et une prise en
  mémoire attend si le dialogue d’enregistrement est annulé (#136, #143, #152).
- **Studio** : verrouiller un élément ne le déplace plus, et le verrou peut ne valoir que
  pour une variante. **Aligner en haut** et **Répartir en hauteur** s’ajoutent. Une autre
  disposition est proposée quand un texte ne tient pas (#145, #148).
- La cible d’un agrandissement se trace ou se retrouve dans chaque langue. Une capture restée
  en mémoire s’enregistre depuis le Studio, sans perdre la composition (#143, #149).
- La cible d’un agrandissement se trace sur la capture et le trait y mène. Après un
  remplacement, l’ancienne et la nouvelle cible se comparent (#146, #149).
- La charte d’une autre composition du projet se reprend sur demande (#147).
- **Mesurer** : taille, graisse, interligne et ligne de base ne changent plus avec un
  accent ou un jambage. Centre et espacement se mesurent aussi en hauteur, et un
  contrôle incomplet dit pourquoi (#139, #141).
- Chaque revue de **Mesurer** nomme sa capture et ne se dessine que sur elle. Les mesures
  s’affichent avec une virgule en français, sauf dans l’image annotée (#141).
- Sous Sway, une capture glissée vers une autre application y arrive. Plusieurs glissers de
  suite partent tous (#152).
- Une comparaison, un test visuel ou une étape de guide se reprend au même endroit, sans
  photographier la fenêtre de Capture-Craft d’où tu la demandes. Un tracé proche de la taille
  d’origine prend cette taille (#97, #100, #103).
- Fermer la bibliothèque ou quitter pendant l’enregistrement d’une procédure prévient avant de
  perdre les prises, et l’abandonner se confirme (#108).
- Sous Hyprland, **Suivre le guide**, **Saisir l’instant** et la palette du direct flottent et
  restent devant. La sélection a le clavier dès son ouverture, et une fenêtre qui ne rend pas
  son image est refusée au lieu de figer l’application (#108, #113).
- **Simplifier la capture** repère boutons, icônes et images sur un écran sombre comme sur
  un clair, à 1× et à 2×. Les colonnes d’un tableau restent séparées (#116, #123).
- Une forme désignée par une flèche, un encadrement ou un numéro reste visible. Dans un
  guide, la série montre l’illustration commune, tes retouches et les réglages en conflit
  avant de rien appliquer (#117, #118).
- Les titres d’un tableau restent lisibles. Sur papier uni, l’élément visé est dessiné par sa
  forme, et une illustration de ce type déjà validée est à relire. Un curseur tiré ne fait
  qu’un pas d’annulation, et le refus du SVG nomme les éléments en cause (#115, #117, #121).
- Une étape traitée d’une série se rouvre avec ses formes et son accord. Supprimer un
  préréglage, quitter une simplification ou abandonner une série demande confirmation (#118).
- **Guides et versions** tient dans une petite fenêtre et montre les images entières. Un
  double-clic n’efface plus une traduction, et **Suivre le guide** prend la langue choisie
  (#117, #119).
- **Actualiser la capture** signale un bouton qui a changé de nom et demande quoi faire de
  chaque citation (#120).
- Une étape reprise sur un écran d’une autre densité garde ses annotations à la bonne taille,
  et l’échelle se règle. L’alignement automatique marche entre 1× et 2×, et un refus dit
  pourquoi (#99, #103, #104).
- **Enregistreur de procédure** : numéros et flèches ont la même taille apparente sur tous les
  écrans et évitent les textes. Un message proposé comme résultat montre où il a été lu, et ne
  vaut preuve que dans la zone choisie (#109, #111).
- **Suivre le guide** reconnaît une fenêtre capturée avec son cadre et son ombre. Un refus dit
  sa raison (#114).
- Un champ de texte garde le clavier quand un message apparaît ou s’efface au-dessus (#112).
- Un préréglage modifié se propose aux illustrations qui le suivaient, sans rien changer
  seul (#118). Une version plus ancienne de l’application ne lit plus les préréglages une
  fois l’un d’eux modifié.
- **Versions linguistiques** nomme les textes encore lisibles dans l’image (#119).
- **Actualiser la capture** dit quelles formes sont en place, déplacées, ambiguës ou
  manquantes, et retrouve une commande partout dans l’écran (#120).
- **Montrer en direct**, **Démo courte** et **Saisir l’instant** : fermer la bibliothèque ou
  quitter arrête la diffusion et prévient avant de perdre les étapes, la démo ou la série. La
  croix de la palette ne ferme que la palette (#228, #237).
- **Fermer, quitter ou ouvrir une autre capture** ne jette plus un travail en cours sans le
  demander : les vues d’une capture en défilant, un guide modifié, **Mesurer**, **Extraire**,
  **Synthèse**, **Retoucher une copie**, **Relecture** et **Illustration**. Un guide propose
  **Garder un brouillon**, et la fermeture attend la fin de l’enregistrement. Après
  **Continuer**, la question se repose à la fermeture suivante.
- **Enregistreur de procédure** : la pause et l’arrêt gardent les gestes dont l’image n’était
  pas encore arrivée.
- Un guide ou une composition bien enregistrés ne s’affichent plus en échec quand la
  bibliothèque n’a pas pu noter leurs liens.
- Sous Hyprland, Capture-Craft ouvert deux fois ne perd plus ses raccourcis : la première
  instance les garde, la seconde le dit. `Ctrl+Maj+F8` amène la bibliothèque où tu es (#228).
- Sous Hyprland, la palette du direct, la fenêtre du public, la barre d’une épingle et le panneau
  du défilement s’ouvrent entiers, à côté de ce que tu captures (#129, #183).
- **Capture en défilant** : **Ouvrir** et **Reprendre** répondent aussi pendant une vue, et la
  reprise suit une fenêtre déplacée. Une fenêtre prise à 2× garde sa densité (#129).
- Une épingle attachée garde l’écart que tu lui donnes à la main, et la suspension du suivi se
  voit aussitôt (#182). Sous Hyprland, une épingle glissée puis redimensionnée reste où tu
  l’as mise.
- Les aperçus à 100 % sont nets quelle que soit la taille de la fenêtre (#96). L’éditeur retrouve
  sa disposition quand un écran est débranché (#166).
- Le bilan d’espace de la bibliothèque s’accorde : « 1 fichier » (#157).
- La planche de comparaison et les schémas de contrôle suivent la langue de l’interface
  (#27).
- En français, un nombre se tape avec une virgule dans chaque champ : « 1,5 » était ignoré
  sans un mot. L’écran l’écrit de la même façon (#225).
- **Saisir l’instant** dit dans combien de temps vient la prochaine prise d’une série à
  intervalles (#207).
- Le choix courant d’une liste et le texte sélectionné dans un champ se lisent : ils
  étaient écrits en bleu sur bleu (#119, #124).
- `ccraft aide` donne aussi le manuel de `comparer`, `guide`, `inspecter`, `maquette` et
  `studio` (#142).
- **Studio** et **Mesurer** : deux projets dont le nom porte une espace ou un accent ne se
  confondent plus (#147).
- Sur Mac, les boutons rouge, jaune et vert ne recouvrent plus le titre ni les
  premières commandes des pages ouvertes à la place de l’éditeur ou de la
  bibliothèque : Studio de présentation, comparaison, montage, aperçu de sortie
  et les autres. La bande qui porte ces boutons déplace la fenêtre (#308).

## [1.0.2] — 2026-12-23

### Ajouté

- **Montage évolutif** réunit des prises successives dans un plateau
  flottant. Légende et dispose les extraits, puis reprends-en un seul en
  vérifiant ses masques et annotations. Garde le projet en privé et livre
  une image ou plusieurs PNG ([manuel](docs/montage.md), #291 à #302).
- **Multizone** rassemble plusieurs extraits d’un ou plusieurs écrans figés.
  Appuie sur **Z**, trace les rectangles, puis compose une image ou enregistre
  un PNG par zone. Les modèles se réutilisent après vérification. Les portions
  de bureau entre les zones restent hors de la capture
  ([manuel](docs/multizone.md), #279 à #290).

## [1.0.1] — 2026-12-23

### Corrigé

- Le site et l’application identifient **yg-devworks** comme éditeur de Capture-Craft.
  Le nom apparaît dans la rubrique **Mises à jour** et dans la notice des trois archives.

## [1.0.0] — 2026-12-22

Capture-Craft 1.0.0 réunit la capture, l’annotation et la création de guides sur macOS,
Windows et Linux avec Hyprland. Compare deux versions d’un écran, prépare une démo et
répercute une correction dans les documents que tu choisis. Le [guide utilisateur](https://capture-craft.yg-devworks.com/fr/guide/)
détaille chaque étape.

Cette version lit les anciens documents et réglages. Elle fige les versions 11 du document
et 12 de la configuration. Les anciennes applications peuvent refuser un fichier qui utilise
ces nouveaux formats. Les exécutables Windows sont non signés.

### Ajouté

- **Répercuter une correction** retrouve les captures réutilisées dans tes
  articles Markdown, rapproche les libellés de leurs légendes et crée des
  révisions pour les seuls usages validés. Dépose un PNG avec son lien,
  garde tes dossiers favoris et prépare des pièces jointes pour GitLab,
  GitHub ou Jira. L’historique permet de retirer un lot encore intact
  ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/diffusion.md), #267 à #278).
- **Faire relire** rassemble les avis sur une capture, un guide ou des
  variantes de maquette. La page autonome fonctionne hors ligne. Les retours
  se réunissent dans un dossier privé. Compare les versions, vérifie les
  corrections puis exporte les points ouverts et leurs preuves en Markdown
  ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/relecture.md), #255 à #266).
- **Données d’exemple** protège une série de captures, un guide ou une démo
  enregistrée. Les libellés et les identités fictives suivent les personnes
  entre les vues. Une relecture précède la création des copies aplaties
  et marquées ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/donnees-exemple.md), #243 à #254).
- **Montrer en direct** sépare les commandes de la fenêtre à partager.
  Masque les informations privées, annote, attire le regard avec le laser,
  fige une alerte ou passe au tableau. Garde des étapes rééditables pour un
  brouillon privé et retrouve une présentation enregistrée dans Démo courte
  ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/montrer-en-direct.md), #228 à #239).

- **Démo courte** enregistre jusqu’à 30 secondes d’une fenêtre ou de sa
  zone utile. Reprends une pellicule, montre les clics, prolonge une alerte
  et vérifie les masques déplacés. Relis le GIF ou le MP4 silencieux avant
  de l’enregistrer seul ou avec trois images, un ticket et un guide
  ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/demo-courte.md), #216 à #227).

- **Saisir l’instant** garde temporairement 5, 10 ou 30 secondes d’une
  fenêtre choisie. Programme une prise ou une rafale, teste une règle de
  détection locale et prépare les vues avant, incident et après pour un
  ticket ou un guide protégé ([manuel](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/instant.md), #204 à #215).

- **Raccourcir** prépare plusieurs extraits réversibles d’une même capture.
  Retire des bandes ou conserve des passages, repère les alertes et les
  totaux, et indique les omissions avec le mode Preuve. Réutilise les
  modèles après vérification. Exporte les extraits protégés vers le
  presse-papiers, un guide, le Studio ou via `ccraft raccourcir`
  ([guide](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/raccourcir.md), #192 à #203).

- **Épingles et recette graphique** permet d’épingler un détail, de rappeler
  un groupe et de comparer la référence à une fenêtre. Le recalage sépare
  les mouvements de la fenêtre des écarts locaux. Sept règles, un rapport
  graphique, un brouillon de ticket et l’historique des corrections
  complètent [l’atelier](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/recette.md) (#180 à #191).
- **Extraire** permet de sélectionner du texte sur une capture protégée et
  de réunir des passages de plusieurs images. Les vues Tableau, Code,
  Journaux et Données proposent une relecture avec agrandissement (#168 à #174).
- Crée un modèle de champs, teste-le sur plusieurs captures et reprends
  les anomalies du lot. Copie ou exporte le résultat en texte, TSV, CSV,
  XLSX, JSON ou Markdown. `ccraft extraire` vérifie les sources et automatise
  l’export avec Tesseract. Voir le [guide](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/v1.0.0/docs/extraction.md) (#175 à #179).

- La barre s’adapte à la zone capturée. Sur une zone haute, elle se place sur le côté.
  En plein écran, elle passe du haut au bas. Espace permet d’annoter dessous (#90).
- Les profils Ticket, Documentation et Complet regroupent les outils et leurs styles.
  Tu peux les personnaliser, les dupliquer et les associer à un préréglage. J et Maj + J
  parcourent les profils dans les deux sens (#91, #92). La configuration passe en
  version 12 uniquement quand les réglages l’exigent.

- Avant de partager, compare le presse-papiers et le PNG. Vérifie le poids du fichier,
  le filigrane, les masques et la lisibilité à largeur réduite (#93, #96).
- Chaque profil peut signaler ou bloquer cinq risques. Le profil Confidentiel garde la
  prise en mémoire et demande un accord avant la copie ou l’export du PNG (#94, #95).

- Compare deux captures côte à côte, avec un volet ou par transparence. Navigue entre les
  écarts, règle les zones et la tolérance, puis exporte une planche annotée (#97 à #99).
- Donne un nom à un test visuel pour le rejouer et retrouver chaque version. La commande
  `ccraft comparer` applique les mêmes règles et renvoie le code 3 en cas de régression
  (#100, #101).

- Garde un guide en brouillon, relis ses étapes et retrouve ses anciennes versions dans
  la bibliothèque. Vérifie les masques séparément avant d’approuver la révision. Les
  commandes `ccraft guide analyser` et `ccraft guide regenerer` utilisent le même dossier
  privé que l’application (#102, #106, #107).

- Actualise une capture ou une série d’étapes à partir d’une nouvelle prise, d’un
  fichier ou du presse-papiers. Vérifie chaque cible, puis rapproche les consignes
  et les ajouts manuels du README avant de produire un autre dossier (#103 à #105).

- Enregistre une procédure, adapte le parcours et partage un lecteur autonome.
  Crée une illustration simplifiée, puis adapte ses textes à une autre langue
  sans reprendre la capture (#108 à #121).
- Prépare des variantes de maquette et un ticket illustré. Capture un contenu
  défilant et exporte-le en PNG, en plusieurs images ou en PDF (#122 à #135).
- Mesure les distances, le contraste et les couleurs. Utilise le studio pour
  présenter une capture et préparer plusieurs formats (#136 à #150).
- Organise la bibliothèque en collections et en piles, automatise le classement
  et vérifie les usages avant le nettoyage (#151 à #159).

- Dans l’éditeur, règle l’outil ou la sélection et corrige directement les bulles.
  Nomme, cache, verrouille, groupe et ordonne les annotations. Repère les masques
  sans les retirer. Les propriétés des objets sont enregistrées en version 11 du
  document et prises en compte par `ccraft` (#160 à #162).
- Trouve les actions avec ⌘ + K ou Ctrl + K. Organise les panneaux dans six espaces,
  retrouve leur disposition par écran et passe en mode Concentration avec F10
  (#163 à #167).

### Corrigé

- Sous Linux, au pavé tactile, tenir **Espace** ne déplaçait pas la zone : Hyprland coupe le pavé
  dès qu’une touche est tenue. Il reste actif le temps de la capture, puis ton réglage revient — #241.

## [0.18.1] — 2026-12-21

Un correctif pour Linux : l’icône ne manque plus quand l’application démarre avant la barre du bureau.
Rien ne change sous macOS et Windows. Les exécutables Windows de cette version sont non signés.

### Corrigé

- Sous Linux, lancée avant la barre du bureau — à l’ouverture de session —, l’application n’avait pas
  d’icône jusqu’à son relancement, et fermer l’accueil la quittait. L’icône attend maintenant la barre
  et s’y pose dès qu’elle arrive — #240.

## [0.18.0] — 2026-12-20

Une nouvelle allure pour toute l’application : de nuit, des icônes au trait, la couleur pour ce qui
est choisi, les réglages d’un outil à découvert. Les outils se tiennent contre la zone, et Espace la
déplace. Les documents et les réglages s’écrivent comme avant. Les exécutables Windows de cette version
sont non signés.

### Ajouté

- **Espace** tenue, un glisser déplace la zone de capture sans changer sa taille : pendant qu’on
  l’annote, quel que soit l’outil, pendant qu’on la trace, comme après ⇧⌘4 sous macOS, et sur la
  zone que rappelle **L**. Pendant un tracé ou sur cette zone, Espace ne passe plus à la fenêtre ;
  **W** y mène toujours. ADR 0064 — #87.

### Modifié

- Toute l’application est bleu nuit, quel que soit le thème du système : la bibliothèque, les
  réglages, l’accueil, l’éditeur avec son fond et son tiroir, la vignette et les dialogues. Sous
  macOS, la bibliothèque, les réglages et l’accueil ne sont plus faits de contrôles du système, et
  les boutons de la fenêtre se tiennent dans leur en-tête. La police, l’ordre des boutons d’un
  dialogue, l’alerte de macOS et le choix d’un fichier restent ceux du système. ADR 0066 — #89.
- Les réglages se rangent en dix rubriques, une par page, au lieu d’une longue page à faire défiler.
  Ce qui empêche un réglage de s’appliquer se lit en haut de chaque page. ADR 0066 — #89.
- L’accueil met la capture en avant, la bibliothèque et l’éditeur au-dessous, puis les quatre
  dernières captures ; un clic sur l’une d’elles l’ouvre dans l’éditeur. ADR 0067 — #89.
- La bibliothèque montre des aperçus de même forme, remplis depuis le coin haut gauche de la capture,
  et rappelle ses touches en bas de la fenêtre. ADR 0066 — #89.
- Un contour bleu montre le contrôle atteint avec Tab, dans toutes les fenêtres. ADR 0066 — #89.
- La barre des outils se tient contre la zone qu’on annote, et la suit, au lieu de rester au bord de
  l’écran. Les tampons et le masquage assisté s’ouvrent aussi à côté d’elle. ADR 0064 — #87.
- Toutes les icônes sont au trait, d’un seul gris, dessinées pour rester nettes sur un écran
  ordinaire. La couleur ne sert plus qu’à ce qui est choisi, et aux repères des listes. Les boutons
  n’ont plus de fond au repos, ni d’animation au survol. Ils ne prennent plus la couleur
  d’accentuation du système. ADR 0065, ADR 0067 — #87, #89.
- L’éditeur a une seule barre, dans l’en-tête de sa fenêtre. Les styles, les couleurs et les
  épaisseurs de l’outil en main se prennent d’un clic, dans un panneau posé sur la toile ; faute de
  place, une partie passe dans un menu. « Enregistrer » et « Copier et fermer » sont dans le menu à
  droite de « Copier ». Le bas de la fenêtre montre l’application capturée ; le nom du fichier est
  dans sa bulle. ADR 0067 — #89.
- Pendant l’annotation sur l’écran, les réglages de l’outil sont sous la barre, à découvert. Les
  boutons n’y sont plus translucides. ADR 0065, ADR 0067 — #87, #89.
- La fenêtre de l’éditeur ne se réduit plus au-dessous de 1050 points sous macOS, 970 sous Windows et
  Linux. ADR 0067 — #89.

### Corrigé

- Les textes de l’interface étaient étirés en hauteur sur un écran ordinaire. ADR 0067 — #89.

### Supprimé

- Le bouton « Glisser » de la bibliothèque : une capture se glisse en tirant son image. « Montrer dans
  le Finder » ou dans l’Explorateur est dans le menu du clic droit. ADR 0067 — #89.
- La variable `CAPTURE_CRAFT_THEME` : il n’y a plus qu’un thème. ADR 0066 — #89.

## [0.17.1] — 2026-12-19

La zone tracée s’annote sur l’écran, aussi chez qui avait coché « Copier l’image » avant la 0.17.0.
Les documents s’écrivent comme avant. Les exécutables Windows de cette version sont non signés.

### Corrigé

- L’annotation sur l’écran restait cachée à qui avait coché « Copier l’image » avant la 0.17.0 : la
  vignette, qui était alors le défaut, s’était écrite avec. Ce réglage passe à « Annoter sur
  l’écran » et « Copier l’image ». Les autres réglages, et les préréglages, se gardent. Pour revenir
  à la vignette : réglages, « Après la capture ». Ce choix-là, vignette et copie, requiert désormais
  Capture-Craft 0.17.0. ADR 0061 — #86, #83.

## [0.17.0] — 2026-12-19

Après le tracé, la capture s’annote désormais sur l’écran lui-même ; la vignette ne paraît plus
d’elle-même. Pour la retrouver : réglages, « Après la capture », cocher « Montrer la vignette » à la
place d’« Annoter sur l’écran ». Les documents s’écrivent comme avant. Des réglages où cette action
est choisie à côté d’une autre, ou dans un préréglage, requièrent Capture-Craft 0.17.0 ; les
versions précédentes les refusent et le disent. Les exécutables Windows de cette version sont non
signés.

### Ajouté

- L’annotation sur l’écran figé. La zone tracée reste à sa place et à sa taille ; le reste de
  l’écran se voile, et les outils de l’éditeur flottent par-dessus, translucides. Les huit poignées
  retaillent la zone avec n’importe quel outil, et **Espace** tenu efface les contrôles le temps de
  voir dessous. **Entrée** copie l’image annotée, la range et ferme ; **Ctrl+S** — ⌘S sur le Mac —
  la range seulement ; **Ctrl+P** — ⌘P — l’épingle là où elle était ; **Échap** renonce, après une
  question si l’on avait annoté. Seule la zone est enregistrée, jamais le reste de l’écran.
  ADR 0060 — #83.
- « Annoter sur l’écran » parmi ce qui suit une capture, dans les réglages et pour chaque
  préréglage. Les réglages qui nommaient déjà leurs actions les gardent. #83.

### Corrigé

- La page de chaque version disait que l’application Linux ne capture pas l’écran ; elle le fait
  depuis la 0.16.0, sous Hyprland. #82.

## [0.16.0] — 2026-12-19

Un document recadré requiert Capture-Craft 0.16.0 ; les versions précédentes le refusent et le
disent. Les autres documents s’écrivent comme avant. Les exécutables Windows de cette version sont
non signés.

### Ajouté

- La capture sous Linux, sous Hyprland — celui d’Omarchy, par exemple : zone, fenêtre, écran
  entier, texte et couleur, sur plusieurs écrans, avec la vignette, les épingles, l’icône dans la
  barre, le glisser-déposer dans les deux sens et les préréglages. Elle demande `grim`, et
  `tesseract` pour lire le texte. Sur un autre bureau, l’application le dit, et le reste marche
  comme avant. ADR 0057 — #82.
- L’archive Linux contient un fichier `.desktop` et l’icône. #82.
- L’éditeur recadre une capture. L’outil **Recadrer** — touche **X** — montre l’image entière et
  huit poignées : tirer un bord ou un coin, glisser la zone, ou en tracer une autre. La part
  ôtée se voile, et la taille gardée se lit en bas. **Entrée** montre la capture recadrée,
  **Échap** rend la précédente, et les flèches déplacent la zone d’un pixel, de dix avec Maj.
  Rien n’est détruit : reprendre l’outil rend l’image entière. L’image copiée, exportée ou
  partagée, elle, n’a que ce qu’on garde. ADR 0059 — #83.
- `ccraft` lit et rend les documents recadrés ; `reperer` donne ses coordonnées sur l’image
  entière. #83.
- Une zone reprise par **L** s’étire par ses huit poignées, et reste posée : flèches pour la
  déplacer, Entrée ou un clic pour la prendre. #83.

### Modifié

- L’éditeur et la sélection changent de présentation, la même sous Linux, Windows et macOS : des
  boutons séparés posés sur la toile, sans bande, et « Copier » seul à la couleur d’accent. Un
  pointillé cerne l’image qui sera copiée ; le nom, les dimensions et les messages sont dans des
  pastilles, en bas. Sous macOS, la barre de l’éditeur n’est plus celle du système. #83.
- Dans la sélection, les modes sont en haut de l’écran, et la consigne en bas ; elle s’efface dès
  qu’on trace. #83.
- Sous Linux, l’application ne montre plus d’elle-même deux écrans inventés : il faut le demander,
  par `--factice`. #82.

## [0.15.1] — 2026-12-18

Les exécutables Windows de cette version sont non signés. Les documents et les réglages de la
0.15.0 se lisent sans changement.

### Corrigé

- Une mise à jour automatique dont le téléchargement ou l’installation échoue se retente au
  bout d’une heure, et non le lendemain. #28.
- Une version publiée qui se fait passer pour une autre, pour éprouver la mise à jour, ne se dit
  plus « d’essai » dans les réglages. #28.
- Une coupure de courant juste après un enregistrement ne peut plus laisser un fichier vide à la
  place du bon : captures, documents, réglages et exports sont écrits jusqu’au disque avant de
  prendre leur nom. A-24.
- Sous Windows, un fichier qu’un antivirus, l’indexeur ou OneDrive tient un instant ne fait plus
  échouer un enregistrement, un export ou une mise à jour : le renommage se retente. A-24.
- Un dialogue de fichiers ouvert ne fige plus l’application : ses fenêtres se redessinent, et le
  raccourci de capture répond. Le dialogue tient à la fenêtre qui le demande, au lieu de pouvoir
  se perdre derrière elle. A-23.

## [0.15.0] — 2026-12-18

Les exécutables Windows de cette version sont non signés. Les documents et les réglages de la
0.14.0 se lisent sans changement.

### Ajouté

- Capture-Craft se capture lui-même : l’éditeur, la bibliothèque et les réglages se prennent
  comme n’importe quelle fenêtre, dans une zone, en mode fenêtre ou dans l’écran entier.
  L’accueil, les vignettes et les épingles restent hors de l’image. ADR 0056 — #78.

### Modifié

- Sous macOS, une fenêtre de Capture-Craft restée ouverte devant ce qu’on capture est
  maintenant dans l’image ; elle en était effacée. Sous Windows, elle y était déjà. #78.

## [0.14.0] — 2026-12-13

Les documents qui emploient une flèche élégante ou en chevron requièrent Capture-Craft 0.14.0,
comme les thèmes qui les enregistrent : la 0.13 les refuse et le dit. Les exécutables Windows
de cette version sont non signés.

### Ajouté

- Le menu de style de l’outil Flèche propose les quatre styles de CleanShot : **Standard**
  (fût effilé, pointe pleine), **Élégante** (Fancy : fût plus fin, pointe aux ailes
  recourbées), **Courbe** (Curved : un arc, une pointe ouverte en chevron) et **Double** (le
  même arc, une pointe ouverte à chaque bout). La flèche **Classique** reste en tête. Un clic
  donne le profil, la courbure et la double pointe, à l’outil comme aux flèches choisies, et
  une seule annulation le défait. Les bascules *Flèche courbe* et *Double pointe* restent
  pour combiner autrement. Les profils `elegant` et `chevron` demandent la version 9 du
  document et, pour un thème, la version 10 de la configuration. ADR 0055 — #75.

### Modifié

- Le choix de profil de la 0.13 (Classique, Effilée, Pointe ouverte) laisse la place aux
  styles. La pointe ouverte n’est plus proposée, le chevron la remplace. Les documents qui
  l’emploient s’ouvrent et se dessinent comme avant. #75.

## [0.13.1] — 2026-12-12

### Ajouté

- La vignette propose **Copier et fermer** au survol et dans son menu contextuel. L’action
  copie son contenu et ferme cette seule vignette. **Copier** la garde ouverte. #74.

## [0.13.0] — 2026-12-12

Les documents et les thèmes qui utilisent les nouveaux profils de flèche requièrent
Capture-Craft 0.13.0. Les exécutables Windows de cette version sont non signés.

### Ajouté

- Dans l’éditeur, **Copier et fermer** copie la capture annotée puis ferme sa vue. **Copier**
  la laisse ouverte. #74.
- L’outil Flèche propose un fût **effilé** et une **pointe ouverte**, combinables avec la
  courbure et la double pointe. Ces profils demandent la version 8 du document et, pour
  les thèmes qui les enregistrent, la version 9 de la configuration. #74.

## [0.12.0] — 2026-12-08

Une configuration qui écrit le délai de la vignette du presse-papiers est en version 8 : la
0.11.0 la refuse en entier, filigrane compris, et le dit. Sans lui, elle s'écrit comme avant.

### Ajouté

- La capture pour le presse-papiers seulement : ⌃ sous macOS, Ctrl ailleurs, tenue au moment
  où la zone, la fenêtre ou l'écran se prend. L'image est copiée, et rien n'entre dans la
  bibliothèque. Sa vignette laisse le clavier à l'application où l'on colle, propose *Annoter*
  et *Enregistrer*, et se ferme d'elle-même après 5 secondes, ou le délai choisi dans les
  réglages, de 1 à 60 ; la survoler le suspend. *Enregistrer* la range dans la bibliothèque ;
  l'éditeur l'ouvre sans la ranger, et en partir copie l'image annotée. La configuration passe
  en version 8 si le délai change. ADR 0053 — #73.

### Modifié

- Les exécutables Windows restent non signés : Capture-Craft ne prend pas de certificat
  payant. Windows avertit au premier lancement, et le `LISEZMOI.txt` dit comment passer outre.
  Chaque version le déclare pour elle. ADR 0054.

## [0.11.0] — 2026-12-01

Une configuration qui a un projet en cours, un thème enregistré ou un thème choisi est en
version 7 : la 0.10.0 la refuse en entier, filigrane compris, et le dit. Un document qui porte
une ombre est en version 7 aussi, et la 0.10.0 ne l'ouvre pas. Sans eux, l'une et l'autre
s'écrivent comme avant.

### Ajouté

- Les thèmes de l'éditeur : un style par outil — la couleur, la taille, les variantes et
  l'ombre de la flèche, de la bulle, du masque… —, nommé, dans la configuration. L'éditeur
  s'ouvre sur le thème en cours et en change d'un geste, par le menu *Thème* de sa barre, qui
  donne aussi le thème aux annotations choisies. *Enregistrer dans le thème* et *Nouveau
  thème…* y écrivent les styles du moment ; les réglages renomment et retirent les thèmes.
  *Capture-Craft*, le thème par défaut, est fourni et ne s'écrit pas. La configuration passe
  en version 7. ADR 0046 — #64.
- L'ombre sous chaque annotation qui en veut une : la ligne, la flèche, le rectangle,
  l'ellipse, le crayon, le texte, l'étape et le tampon, en plus de la bulle. Elle se règle
  dans le menu *Style* de l'outil. Un document qui en porte une passe en version 7, que la
  0.10.0 refuse. ADR 0046 — #64.
- Le masquage assisté, dans l'éditeur, avec l'outil masque : un bouton lit l'image et propose
  de masquer courriels, adresses IP, jetons et mots de passe, numéros de téléphone, de carte
  ou de compte. Chaque zone se montre d'abord, décochée ; on coche ce qu'on masque, et chaque
  masque est un aplat ou une mosaïque ordinaire, qu'Annuler retire. Rien ne dit que tout est
  masqué : la lecture ne voit pas tout. Sous Linux, le bouton dit qu'il n'y a pas de moteur.
  ADR 0049 — #62.
- Des projets dans la bibliothèque : un dossier par projet, à côté des mois, qui ne contient
  que des images aplaties — leurs originaux et leurs documents restent sous `.originaux`, et
  le dossier d'un projet se copie ou se compresse sans les emporter. Le menu de l'icône
  choisit le projet des nouvelles captures ; la fenêtre de la bibliothèque les montre en
  colonne, en crée, filtre la grille sur l'un d'eux, et change une capture de projet d'un
  clic droit, ses fichiers ensemble — le texte lu compris. Les captures sans projet ne
  bougent pas. ADR 0045 — #68.
- La bibliothèque cherche dans le texte des images, dans sa fenêtre comme dans le tiroir de
  l'éditeur. Le texte se lit une fois, dans l'image d'origine, en tâche de fond : la capture
  qu'on vient de prendre d'abord, puis les anciennes. Il se garde à côté du document, dans
  `.originaux/AAAA-MM/<nom>.txt`, et la corbeille le prend avec l'original. Le format du
  document ne change pas. Une recherche qui ne trouve rien dit combien de captures restent à
  lire, et ce qui empêche de lire. ADR 0048 — #63.
- Le menu de l'icône capture une fenêtre, l'écran entier ou du texte, en plus d'une zone.
  L'écran entier est celui du pointeur, rangé d'un clic, sans sélection. Le menu s'efface
  avant que les écrans soient figés : il n'entre pas dans l'image. ADR 0043 — #61.
- Chaque préréglage a son entrée dans le menu de l'icône, sous son nom, avec son raccourci
  s'il marche. Un préréglage sans raccourci, ou dont le raccourci est refusé, se lance de là.
  #61.
- *Copier une capture récente*, dans le menu de l'icône : les cinq dernières captures, par
  leur date, leur heure et leur application ; un clic en copie une, comme *Copier* de la
  bibliothèque. #61.
- *Enregistrer sous…* sur la vignette, ⌘S ou Ctrl+S : l'image aplatie, filigrane de
  l'enregistrement compris, dans le dossier choisi. #60.
- Un clic droit sur la vignette ouvre le menu du système, avec toutes ses actions : copier,
  enregistrer sous, annoter, épingler, fermer, tout fermer. #60.
- *Rouvrir la dernière vignette fermée*, dans le menu de l'icône et à l'accueil : les dix
  dernières se rouvrent, la dernière d'abord, la capture relue telle qu'elle est devenue. #60.
- Le zoom de l'éditeur. ⌘ ou Ctrl et la molette, ou le pincement, zooment autour du pointeur.
  `⌘=` et `⌘-` — `Ctrl` sous Windows et Linux — vont de palier en palier, de 10 % à 3 200 %,
  sans Maj en AZERTY. Un clic sur le pourcentage de la barre d'état ouvre *Ajuster*, *100 %* et
  les paliers. Zoomée, l'image défile à la molette, ou à la main, Espace tenu, sans rien
  tracer. Agrandie, elle se montre pixel pour pixel, comme `ccraft reperer --zone` : on voit
  où s'arrête un masque. #56.
- La couleur sous le pointeur : la loupe de la sélection cerne un pixel et écrit sa couleur
  en hexadécimal, `#rrvvbb`. `C` la copie, sans rien capturer : la sélection se ferme, et la
  main revient à l'application d'avant, où la coller. #66.
- La sélection prend l'écran entier : **F**, ou le bouton *Écran* de sa barre ; un clic prend
  l'écran sous le pointeur, Entrée celui du pointeur. ADR 0050 — #59.
- **L**, dans la sélection, reprend la dernière zone capturée sur le même écran ; les flèches
  la déplacent d'un pixel, de dix avec ⇧, et Entrée ou un clic dedans la capture. Elle dure
  le temps de l'application. ADR 0050 — #59.
- ⇧ tenue pendant le tracé d'une zone fait un carré. Le bouton des proportions, dans la barre
  de la sélection, fixe un rapport — 1:1, 4:3, 3:2, 16:10, 16:9 — ou une taille tapée, qui se
  capture d'un clic ; une taille plus grande que l'écran est rognée, et la sélection le dit.
  #59.
- Plusieurs captures se choisissent à la fois dans la bibliothèque : ⌘ ou Ctrl et un clic,
  ⇧ et un clic, ⌘A ou Ctrl+A. #67.
- *Exporter un mode opératoire…*, dans la bibliothèque : les captures choisies, ordonnées et
  légendées dans un dialogue, sortent en un dossier neuf — `README.md`, et l'image aplatie de
  chaque étape à côté. Une légende paraît telle qu'on l'a tapée. ADR 0051 — #67.
- `ccraft mode-operatoire` : le même export pour les agents, une `--etape` et sa `--legende`
  par capture. Il refuse l'image d'origine d'un document et un dossier qui existe. #67.

### Modifié

- Chaque outil garde son style : la couleur choisie pour la flèche ne va plus au rectangle.
  Ce qu'on change sur une sélection va à l'outil de chaque annotation choisie. #64.
- Un texte sans fond garde son ombre, sous ses lettres, au lieu de la perdre. #64.
- Dans la sélection, **F** passe à l'écran entier et non plus à la fenêtre : la fenêtre se
  prend par **Espace**, comme avant, ou **W**. La barre montre la lettre de chaque mode.
  ADR 0050 — #59.
- `⌘=`, `⌘-` et `⌘0` — `Ctrl` sous Windows et Linux — n'agrandissent plus toute l'interface,
  dans toutes les fenêtres : les deux premiers sont au zoom de l'éditeur. #56.
- Un glisser ne part plus de la vignette qu'au bouton principal de la souris : un clic droit
  tremblé ouvre son menu, il n'envoie pas la capture ailleurs. #60.
- La version d'essai pour macOS a son propre identifiant, `com.yg-devworks.capture-craft.essai`,
  et s'appelle « Capture-Craft essai » : elle n'enlève plus l'autorisation d'enregistrer
  l'écran à la version installée. La version publiée garde le sien. ADR 0044 — #69.
- Le pipeline d'une version sait signer les exécutables Windows, `capture-craft.exe` et
  `ccraft.exe`, au nom d'Yves Godart, horodatés, avant `SHA256SUMS`. La 0.11.0 part encore
  sans signature, le certificat n'étant pas là, et le dit : Windows avertit au premier
  lancement, comme pour la 0.10.0, et le `LISEZMOI.txt` dit comment passer outre. Une version
  ne part sans signature que si `distribution/windows-sans-signature` la nomme, elle seule.
  ADR 0047, ADR 0052 — #58.

### Corrigé

- Ctrl+Q ne ferme plus la fenêtre qui a le clavier, sous Windows et Linux. Ce raccourci
  d'egui fermait l'éditeur sans rien demander quand le document était enregistré. #65.

## [0.10.0] — 2026-11-29

Un document tamponné est en version 6 : la 0.9.1 le refuse en le disant ; tout le reste
s'écrit et se relit comme avant.

### Ajouté

- Les tampons. L'outil *Tampon*, `I`, ouvre un tiroir à droite : des icônes, des encreurs —
  « APPROUVÉ », « CONFIDENTIEL »… — dans la langue de l'interface, et tes propres tampons. Un
  clic pose le tampon à sa taille, un glissé à la sienne, sans le déformer ; il tourne, s'étire
  par un coin sans se déformer, et *Style* ▾ règle son opacité. Le document contient le dessin
  de chaque tampon posé, vectoriel ou image : il se rend pareil partout. ADR 0042 — #53.
- Le détourage : une zone tracée sur la capture devient un tampon, son fond rendu transparent
  et ses bords adoucis. Il se prend sur l'image telle qu'on la voit : ce qu'un masque cache ne
  passe pas dans le tampon. Les tampons de l'utilisateur sont des PNG, dans le dossier
  `tampons` voisin de la configuration ; une image s'importe, un tampon se jette à la
  corbeille. #53.
- `ccraft tampons`, `ccraft tamponner` et `ccraft detourer` : la bibliothèque standard, poser un
  tampon — standard ou PNG — sur un document, détourer une image. Le skill des agents les
  connaît. #53.

## [0.9.1] — 2026-11-24

### Corrigé

- Sous Windows, la mise à jour passe sur un réseau qui ne laisse pas vérifier la révocation
  des certificats, comme souvent en entreprise. Elle y échouait à chaque essai, sur
  « CRYPT_E_NO_REVOCATION_CHECK ». Un certificat connu révoqué reste refusé. Une
  installation touchée ne peut pas recevoir cette correction d'elle-même : la 0.9.1 s'y
  installe une fois à la main. #51.
- Sous Windows, le message d'une mise à jour en échec garde ses accents. #51.

## [0.9.0] — 2026-11-21

### Modifié

- La barre de l'éditeur tient sur une rangée, comme celle de CleanShot X : les outils, puis les
  réglages de l'outil en menus — *Couleur*, *Style*, *Taille* ou *Texte*, et *Disposition*
  quand des annotations sont choisies. Un menu montre ses choix en images — pastilles,
  formes, épaisseurs, alignements —, leur nom en bulle ; sous macOS, en palettes du système.
  Le bouton d'un menu montre la couleur ou le style en cours. La rangée des réglages,
  dessous, disparaît. Dans une fenêtre trop étroite, les outils se replient en un menu
  *Outil* ; sous macOS, la barre du système cache ce qui déborde. ADR 0041 — #50.

## [0.8.0] — 2026-11-21

Ce qu'elle écrit avec ses nouveautés ne se relit plus avec la 0.7.0 : un document qui tourne
une annotation, habille une bulle, relie une loupe ou porte des repères est en version 5. La
0.7.0 le refuse en le disant ; tout le reste s'écrit et se relit comme avant.

### Ajouté

- Les poignées. Une annotation choisie s'étire par huit poignées : un coin depuis le coin
  opposé, un côté sur un seul axe. Une neuvième, au-dessus d'elle, la fait tourner ; près d'un
  multiple de 15°, la rotation s'y pose. Le rectangle, l'ellipse et le texte tournent ; un
  texte s'étire lettres comprises. Plusieurs annotations choisies s'étirent ensemble ; une
  ligne ou une flèche, par ses bouts. ADR 0040 — #48.
- La sélection multiple. Maj et clic ajoute une annotation à la sélection ou l'en retire ; Maj
  et une zone l'étend. ⌘A — Ctrl+A — choisit tout. Les flèches poussent ce qui est choisi d'un
  pixel, de dix avec Maj. #49.
- Aligner et répartir. La barre d'une sélection aligne ses bords ou ses centres sur la
  sélection, sur l'image ou sur le repère le plus proche. Elle répartit à vides égaux entre les
  extrêmes, d'un bord à l'autre de l'image ou entre deux repères, ou à un écart donné. #49.
- Les règles et les repères. ⌘R — Ctrl+R — montre des règles graduées en pixels de l'image, en
  haut et à gauche. On en tire un repère : horizontal de celle du haut, vertical de celle de
  gauche. Un repère se reprend sur l'image, et s'en va rendu à sa règle. Le document les
  garde ; ils ne se dessinent pas. ADR 0040 — #47.
- La grille et l'aimant. ⌘G — Ctrl+G — montre une grille, dont le pas se règle dans la barre
  d'état. Ce qu'on déplace, étire ou trace en zone s'aimante à la grille, aux repères, aux
  bords et au centre de l'image et des autres annotations ; une ligne de rappel montre où. ⌘
  ou Ctrl tenu le suspend le temps d'un geste ; *Aimant*, dans la barre d'état, le coupe.
  #49.
- Le phylactère, outil *Bulle*, touche D. On appuie sur ce qu'elle désigne et on relâche où
  elle s'écrit ; un simple clic l'écrit à côté. Sa forme — arrondie, rectangle, ovale, nuage,
  cri —, sa queue — pointe, courbe, pensée, trait —, son bord et son ombre se règlent, pour
  elle comme pour un texte encadré. Les lignes d'un texte s'alignent à gauche, au centre ou à
  droite. ADR 0040 — #46.
- La loupe reliée. Elle cerne son détail et le relie à sa lentille : net, pointillé, faisceau,
  bulle, éclair, ou rien. Reliée, sa lentille naît à côté de son détail, dans l'image.
  ADR 0040 — #45.
- `ccraft` rend la version 5 comme l'éditeur ; `ccraft aide document` la décrit, et le skill
  l'emploie.

## [0.7.0] — 2026-11-21

Ce qu'elle écrit avec ses nouveautés ne se relit plus avec la 0.6.0 : une configuration qui
règle ce qui suit chaque capture, qui a un préréglage, ou qui choisit la langue du texte
reconnu, est en version 6 ; un document qui porte un projecteur, une loupe, une bulle ou un
fond dégradé est en version 4. La 0.6.0 les refuse en le disant ; tout le reste s'écrit et se
relit comme avant.

### Ajouté

- Ce qui suit chaque capture se règle : la vignette, la copie de l'image, l'éditeur — aucune,
  une ou plusieurs. La capture entre toujours dans la bibliothèque. Sans vignette, ce qu'elle
  avait à dire — un écran manquant, une copie refusée — se dit à l'accueil. ADR 0035 — #34.
- Les préréglages : un nom, un raccourci, le mode où s'ouvre la sélection — zone ou fenêtre —
  et des actions qui remplacent celles de chaque capture. « Zone puis copier » se fait d'un
  geste, et sous macOS la main revient à l'application d'avant, où coller. Le raccourci se
  choisit parmi ceux qui tiennent sur un clavier AZERTY comme QWERTY ; un raccourci refusé, ou
  gardé par macOS, se dit à l'accueil et sous son préréglage. ADR 0035 — #34.
- L'image épinglée : une capture gardée sous les yeux, au-dessus de tout, pendant qu'on
  travaille ailleurs. Elle s'épingle par le bouton en haut à droite de la vignette, ou par le
  menu de l'icône : *Épingler un fichier…* — une image PNG ou un document — et *Épingler le
  presse-papiers*. Elle se déplace en la glissant, ou aux flèches ; la molette ou le
  pincement la grandit, ⌥ ou Alt et la molette règlent son opacité ; un double-clic l'annote,
  Échap la ferme, ⌘C ou Ctrl+C la copie. Son menu, au clic droit, règle sa taille, son
  opacité, ses coins arrondis, sa bordure et son ombre. *Verrouiller* laisse passer les
  clics : le menu de l'icône ou l'accueil la déverrouille. *Masquer les épingles* les cache
  toutes. Elle ne montre que l'image aplatie, jamais l'original d'une capture. Sous Linux,
  ni opacité, ni coins, ni ombre. ADR 0038 — #36.
- Le texte reconnu, et les codes QR. Dans la sélection, **T** passe en mode texte : la zone
  tracée devient du texte dans le presse-papiers, avec ses sauts de ligne, ou sur une seule
  ligne si ⇧ est tenue en lâchant. Une carte le montre, et recopie l'autre façon d'un clic.
  Une zone qui montre un code QR donne son contenu. Le moteur est celui du système — Vision
  sous macOS, `Windows.Media.Ocr` sous Windows ; Linux n'en a pas, et le dit — ; les codes QR
  se lisent partout. Le réglage *Texte reconnu* choisit la langue, ou la laisse au système ;
  une langue que le système ne lit pas se dit, et rien n'est copié. ADR 0039 — #35.
- Assembler des captures : une image déposée près d'un bord de la capture ouverte dans
  l'éditeur s'y accole — un fichier, une capture de la bibliothèque avec ses annotations, un
  document. Pendant le survol, la toile montre le bord choisi ; au cœur de l'image, le dépôt
  ouvre, comme avant. L'assemblage est une nouvelle image d'origine : dans la bibliothèque,
  elle remplace l'original à l'enregistrement ; ailleurs, elle prend un nom libre,
  `capture-assemblee.png`, à côté. Annuler le retire. `ccraft accoler` fait de même. Le
  format ne change pas : un assemblage se relit avec la 0.6.0. ADR 0036 — #37.
- Le projecteur : il voile l'image hors de sa zone, rectangle ou ellipse, pour y mener l'œil.
  Plusieurs projecteurs percent un même voile, léger, moyen ou dense ; les flèches et les
  bulles posées ensuite restent nettes. Le voile n'est pas un masque : ce qu'il assombrit se
  lit encore. Accolée à une autre, une capture garde son voile sur elle seule. Touche P.
  ADR 0037 — #44.
- La loupe : un détail de l'image, agrandi deux, trois ou quatre fois dans une lentille
  rectangulaire ou ronde, cernée et ombrée. Elle naît sur son détail ; on la tire ensuite où
  elle ne cache rien ; choisie, elle cerne de pointillés le détail qu'elle agrandit. Elle
  montre son détail net même sous le voile d'un projecteur, et jamais ce qu'un aplat ou une
  mosaïque cache. Touche G. ADR 0037 — #44.
- La bulle, quatrième style du texte : un texte encadré qui pointe. Un clic pose sa pointe, le
  texte s'écrit en haut à droite ; la pointe se tire comme une poignée, et la bulle se déplace
  avec elle. ADR 0037 — #44.
- Le style de cadre *Fond* : la capture posée sur un dégradé — Aurore, Lagon, Pêche, Menthe,
  Brume ou Ardoise —, coins arrondis et ombre douce, sur une marge de trois largeurs. Le
  dégradé est tramé : pas de bandes. Il ne se pose pas d'office sur chaque capture : la
  configuration ne le connaît pas. ADR 0037 — #44.
- `ccraft` rend les quatre comme l'éditeur ; `ccraft aide document` les décrit, et le skill
  des agents sait s'en servir pour une page de notice.

## [0.6.0] — 2026-11-21

Ce qu'elle écrit avec ses nouveautés ne se relit plus avec la 0.5.0 : un document qui porte
une flèche courbe ou à double pointe, ou un texte encadré, est en version 3 ; une
configuration qui choisit un cadre pour chaque capture, ou ne détoure plus les fenêtres, est
en version 5. La 0.5.0 les refuse en le disant ; tout le reste se relit comme avant.

### Ajouté

- Une fenêtre capturée sort détourée : ses coins arrondis, comme ceux des fenêtres du
  système, sur un fond transparent, et son ombre. C'est un cadre du document : l'éditeur le
  change ou le retire, et l'original reste la découpe de l'écran. Une fenêtre coupée par le
  bord de l'écran, ou qui le couvre, n'en reçoit pas. Le réglage *Détourer les fenêtres
  capturées*, activé par défaut, le retire ; retiré, il fait passer la configuration en
  version 5, que la 0.5.0 refuse. ADR 0031 — #41.
- Un cadre posé sur chaque capture : le réglage *Cadre de chaque capture* choisit l'un des
  styles de l'éditeur — filet, ombre, déchiré, relief, passe-partout — et ses réglages. Il va
  dans le document de la capture : l'éditeur le change ou le retire. Sur une fenêtre détourée,
  il en garde les coins arrondis et l'ombre. Choisi, il fait passer la configuration en
  version 5. ADR 0032 — #42.
- Les vignettes s'empilent : une nouvelle capture pose sa carte dans le coin, les précédentes
  montent au-dessus, et la plus ancienne se ferme quand la pile atteindrait le haut de
  l'écran. Chaque carte garde ses actions ; *Tout fermer*, au survol, les ferme toutes. ⌘C ou
  Ctrl+C copie la carte sous le pointeur, sinon la plus récente ; Échap ferme la plus récente.
  Chaque carte est une fenêtre à elle. ADR 0033 — #40.
- Des styles de flèche et de texte. La flèche se courbe — tirer la poignée de son milieu la
  plie, sa pointe suit la courbe — et prend une double pointe : deux bascules de sa barre.
  Le texte s'écrit à liseré, simple, ou encadré, sur un fond aux coins arrondis de la couleur
  choisie. Le style choisi s'applique à ce qui est sélectionné et reste pour les suivants.
  `ccraft` les rend comme l'éditeur. ADR 0034 — #43.

### Modifié

- Le format du document passe en version 3 : la flèche courbe (`milieu`) ou à double pointe
  (`double`), et le texte sur un fond (`fond`). Un document qui ne les emploie pas s'écrit
  toujours en version 1 ou 2 ; un document qui les emploie s'écrit en version 3, que la 0.5.0
  refuse en le disant trop récent. ADR 0034 — #43.
- La vignette est une carte : l'image seule, aux coins arrondis et à l'ombre du système, sans
  barre d'icônes ni légende. Au survol, un voile porte *Copier*, *Annoter* et le bouton qui
  ferme ; la carte entière se glisse vers une autre application. Les messages — une copie, un
  échec — se lisent sur la carte sans la survoler. Elle entre en glissant depuis le bord de
  son côté, sauf si elle passerait sur un autre écran, ou si le système réduit les
  animations. ADR 0030 — #39.

### Corrigé

- ⌘C ou Ctrl+C sur la vignette copie la capture : il ne faisait rien. egui en fait un
  événement de copie, que la vignette n'écoutait pas — #40.
- La vignette que le pointeur quitte retire son voile : elle pouvait le garder, ses boutons
  dessus, jusqu'au prochain événement — #40.

## [0.5.0] — 2026-11-20

C'est la première version que la 0.4.0 installe d'elle-même : au lancement suivant, ou dans
la journée, elle la trouve, la vérifie et la pose ; elle prend au relancement. En mode
*Proposées*, elle demande d'abord ; en mode *À la demande*, *Rechercher maintenant* dans les
réglages.

### Ajouté

- Une capture d'un écran Retina, ou d'un écran Windows à 150 %, dit sa densité dans son PNG —
  144 ppp sur un Mac Rétina. Collée ou glissée dans une application qui la lit, elle y paraît
  à sa taille d'écran, et non plus au double. La densité passe de la capture à l'original, à
  l'image visible de la bibliothèque, à la copie, à l'export et au rendu de `ccraft` ; une
  capture à 1× s'écrit comme avant, à l'octet. ADR 0028 — #31.
- Un réglage, *Réduire à 1× les captures d'un écran haute densité*, dans une section
  *Captures* : l'image qui sort — copie, glisser-déposer, bibliothèque, export — prend la
  taille qu'elle a à l'écran, pour les pages web, les issues et les messageries, qui ne lisent
  pas la densité. Chaque pixel est la moyenne de ceux qu'il recouvre ; le filigrane et le
  cadre sont posés avant. L'original garde tous ses pixels : retirer le réglage les rend.
  Choisir la réduction écrit `configuration.json` en version 4, que la 0.4.0 refuse —
  ADR 0028, #31.
- Copier pose l'image **et** un fichier qui la porte : coller dans le Finder, l'Explorateur
  ou un champ de téléversement GitLab marche. Le fichier, au nom de la capture, s'écrit pour
  chaque copie dans les caches de l'utilisateur, avec les octets mêmes de l'image copiée ; les
  copies de plus d'un jour s'effacent à la copie suivante, jamais la dernière. Sous Windows,
  le presse-papiers reçoit le PNG de Capture-Craft, densité comprise, puis `CF_DIBV5` et le
  fichier — ADR 0029, #32.
- Les réglages ont une section *Vignette* : son côté de l'écran, à gauche ou à droite, et sa
  fermeture une fois la capture déposée ailleurs par un glisser — un glisser abandonné la
  laisse ouverte. Changer l'un ou l'autre écrit `configuration.json` en version 4 — #33.
- Un skill pour les agents, `skills/capture-craft` : il apprend à Claude Code — ou à tout
  agent qui a un terminal — à annoter une capture avec `ccraft` — flèches, encadrés, textes,
  étapes, cadre —, à en passer les secrets en revue et à les masquer en aplat ou en mosaïque,
  à vérifier chaque masque de près, à monter un mode opératoire en plusieurs captures, et à
  retrouver une capture dans la bibliothèque sans y toucher. Il voyage dans chaque archive ;
  il s'installe en copiant le dossier dans `~/.claude/skills/`. Pas de serveur MCP.
  ADR 0027 — #29.
- `ccraft reperer IMAGE.png|DOCUMENT.json --sortie REPERES.png [--zone X,Y,LARGEUR,HAUTEUR]` :
  une image de travail quadrillée, chaque ligne marquée de sa coordonnée en pixels de l'image,
  les chiffres dans des bandeaux hors de l'image. Un document s'y voit rendu, masques posés,
  sans son cadre ; `--zone` découpe une région et l'agrandit pixel pour pixel. De quoi placer
  une annotation sans deviner, et vérifier qu'un masque couvre ce qu'il doit — #29.
- `ccraft aide document` et `ccraft aide configuration` rendent le format du document et celui
  de la configuration, tels que cette version de `ccraft` les lit — #29.

## [0.4.0] — 2026-11-20

### Ajouté

- Capture-Craft se met à jour : au lancement puis chaque jour, il cherche une nouvelle version
  dans les releases du projet, télécharge l'archive de son système par le `curl` du système,
  la vérifie — son empreinte dans `SHA256SUMS`, et sous macOS la signature Developer ID et
  Gatekeeper —, et la met à la place de l'application, et de `ccraft` s'il est posé à côté.
  Elle prend au relancement : un bouton *Relancer* à l'accueil, dans les réglages et dans le
  menu de l'icône, qui demande d'abord d'enregistrer une capture en cours. Les réglages ont une
  section *Mises à jour* : *Automatiques*, par défaut, *Proposées*, qui demandent avant
  d'installer, *À la demande*, qui ne contacte aucun serveur ; la version installée, la
  dernière recherche, et *Rechercher maintenant*. Un échec — un dossier où l'on n'écrit pas,
  une archive qui ne correspond pas à son empreinte, le réseau — se dit à l'accueil et dans
  les réglages. Choisir un autre mode qu'*Automatiques* écrit `configuration.json` en
  version 3, que la 0.3.0 refuse. Les versions d'essai ne se mettent pas à jour. La 0.4.0
  elle-même s'installe encore à la main, une dernière fois : la 0.3.0 ne sait pas se mettre à
  jour ; les versions suivantes viendront seules. ADR 0026 — #28.

## [0.3.0] — 2026-11-20

### Ajouté

- L'application parle anglais : toute l'interface — accueil, vignette, éditeur, bibliothèque,
  réglages, menu de la barre, messages d'erreur — existe en français et en anglais
  britannique. Elle prend la langue du système si elle la parle, l'anglais sinon. Les
  réglages ont une section *Langue* — *Système*, *Français*, *English* — qui prend au
  lancement suivant, et le disent. Le choix s'enregistre dans `configuration.json`, qui passe
  en version 2 seulement quand une langue est choisie : la 0.2.0 continue de lire celle de
  qui n'en choisit pas. Sous macOS, les textes du système dans l'application — le menu des
  champs de texte — suivent la même langue, et Capture-Craft paraît dans *Langue et région ›
  Applications*. La recherche de la bibliothèque trouve un mois en toutes lettres dans les
  deux langues. Les messages de `ccraft`, et les erreurs du cœur qui remontent dans
  l'interface, restent en français. ADR 0025 — #27.

### Modifié

- Sur le Mac, le chrome est fait des contrôles de macOS au lieu de les imiter : la barre
  d'outils de l'éditeur et de la bibliothèque est une `NSToolbar` — SF Symbols, outils en
  contrôle segmenté, `Copier` teinté de l'accent sous macOS 26 —, la barre des réglages un
  accessoire de la barre de titre, la recherche celle du système, l'alerte « Enregistrer ? »
  une feuille `NSAlert`, et l'accueil est fait de vues AppKit. Le titre de l'éditeur porte
  le document : son fichier, et le point du bouton de fermeture tant qu'il n'est pas
  enregistré. egui ne dessine plus que le contenu ; Windows et GNOME gardent l'allure
  dessinée. ADR 0024 — #16.
- Le texte du tiroir vide de la bibliothèque garde une marge de chaque côté — #16.
- Le site propose la 0.2.0, et ses textes la suivent : l'éditeur à dix outils, le numéro et
  le cadre dans le guide, le filigrane, le tiroir de la bibliothèque. Seules la mosaïque et
  l'aplat y sont encore dits détruire ce qu'ils couvrent ; la pixelisation, non.

### Corrigé

- Sur plusieurs écrans, la capture commence sur l'écran où est le pointeur : sa fenêtre de
  sélection prend le clavier et montre la barre des modes dès la première image, et la
  sélection suit le pointeur d'un écran à l'autre. Sous macOS, la sélection de chaque écran
  reçoit les mouvements du pointeur sans être au premier plan ; avant, l'écran où l'on
  voulait capturer restait inerte — ni réticule, ni loupe, ni fenêtre éclairée — #23.

## [0.2.0] — 2026-11-20

### Ajouté

- Le masque en ellipse, au lasso — un clic par sommet, refermé d'un double-clic, de `↩` ou
  d'un clic sur le premier sommet ; `⌫` retire le dernier — et à main levée. Un pixel est
  masqué en entier ou pas du tout, selon que son centre est dans la zone ; un tracé qui se
  croise ne laisse pas de trou. ADR 0023 — #20.
- La pixelisation, troisième motif du masque : chaque carreau prend la teinte moyenne de ce
  qu'il couvre. Elle garde l'allure de la zone et ne détruit pas — un texte court se
  reconstitue, et la bulle de son bouton le dit ; l'aplat et la mosaïque restent les motifs
  qui ne lisent rien, et rien de ce qu'ils couvrent ne passe à travers une pixelisation.
  ADR 0022 — #20.
- Choisir plusieurs annotations : l'outil Sélection trace un rectangle, une ellipse, un
  lasso ou une forme libre hors des annotations, et choisit celles qu'elle entoure
  entièrement. On les déplace, les recolore, les redimensionne et les efface ensemble, chaque
  fois en un seul pas d'annulation ; un groupe qui porte un masque s'arrête d'un bloc au bord
  de l'image — #20.
- Le filigrane : un texte d'une à cinq lignes et un logo PNG, posés à la copie, à
  l'enregistrement — l'image de la bibliothèque, celle que le glisser-déposer emporte, et
  l'export —, ou aux deux. Graisse, couleur, liseré, opacité, hauteur relative à l'image ou
  en pixels, angle ; un des neuf coins et bords, ou une mosaïque sur toute l'image. Il se
  règle dans une fenêtre de réglages — *Réglages…* sous macOS, *Paramètres…* ailleurs —, avec
  un aperçu, et s'enregistre dans `configuration.json`, logo compris. Il se pose sur la
  capture, sous le cadre. Le document et l'original ne le portent jamais, et la copie ne le
  porte qu'une fois. `ccraft rendre --filigrane` le pose aussi. ADR 0019, ADR 0020 — #21.
- Chaque système chez lui : l'application prend l'allure de macOS 26 sur un Mac, de
  Windows 11 sur un PC, de GNOME sous Linux — leurs mesures, leur police, leurs boutons et
  leurs dialogues. Sous macOS, la barre de titre se fond dans la barre d'outils et les
  boutons vont par capsules ; sous Windows 11, la barre de titre prend la couleur de la
  fenêtre et la vignette a les coins arrondis. La couleur d'accentuation, le thème, le
  contraste augmenté de macOS et la réduction des animations viennent des réglages du
  système. `CAPTURE_CRAFT_SYSTEME` impose l'allure d'un autre système. ADR 0021 — #16.
- `Copier` répond : son icône devient une coche un instant après une copie réussie, dans
  l'éditeur, la bibliothèque et la vignette — #16.
- L'étape numérotée : l'outil **Numéro**, touche `N`, pose d'un clic une pastille numérotée,
  ronde ou carrée, de la couleur et de la taille choisies. Chaque étape prend le numéro de
  la dernière plus un ; le numéro suivant se règle dans la barre — les suivantes continuent
  après lui —, et annuler une étape rend son numéro. Choisie, une étape change de numéro, de
  forme, de couleur et de taille. Le numéro s'écrit en Inter grasse, en blanc ou en presque
  noir selon le fond, et la pastille s'allonge pour un numéro large — #17.
- La bibliothèque dans l'éditeur, en tiroir escamotable à gauche (bouton de la barre,
  `⌘B` / `Ctrl+B`) : les captures par mois, la recherche (`⌘F` / `Ctrl+F`), un clic pour
  ouvrir une capture, copier, glisser, afficher dans le dossier. La corbeille reste à la
  fenêtre de la bibliothèque, que le tiroir ouvre — #15.
- Le cadre d'une capture : l'outil **Cadre** de l'éditeur (`B`) pose un cadre autour de
  l'image — sans cadre, filet, ombre, déchiré, relief, passe-partout —, réglable en couleur,
  taille, coins, côtés déchirés et fond. Il s'enregistre dans le document, se rouvre et
  s'annule comme une annotation, et sort avec l'image aplatie — #18.

### Modifié

- Le format du document passe en version 2, qui ajoute l'étape numérotée. Un document
  s'écrit dans la plus ancienne version qui le contient : sans étape, il reste en version 1,
  lisible par la 0.1.0. Le cœur lit les deux versions et refuse une étape dans un document
  de version 1. ADR 0017 — #17.
- La version 2 du format porte aussi le cadre. Un document encadré s'écrit en version 2,
  que la 0.1.0 refuse en le disant trop récent ; son cadre retiré, il revient à la version 1.
  ADR 0018 — #18.
- La version 2 du format porte aussi le masque en ellipse ou en contour, et la
  pixelisation ; un masque rectangulaire en aplat ou en mosaïque s'écrit toujours en
  version 1. La spécification, § 5.3, admet la pixelisation sous son nom. ADR 0022,
  ADR 0023 — #20.
- Un masque déplacé reste entier dans l'image : il s'arrête contre le bord, au lieu d'en
  sortir jusqu'à son dernier pixel — #20.
- L'éditeur ne se réduit plus en deçà de la largeur où la barre de réglages d'une étape
  choisie tient avec le bouton Supprimer — #17 ; depuis que chaque système a ses mesures,
  et la barre d'outils l'outil Cadre, 920 points sous macOS, 860 sous Windows, 840 sous
  Linux — #16.
- Le site propose la version publiée au téléchargement : `version` dans `site/site.json`,
  des boutons qui mènent aux archives de son tag, et une mise en ligne qui essaie chaque
  lien avant de publier — #12.

### Corrigé

- `Copier` — dans la vignette, la bibliothèque et l'éditeur — met l'image dans le
  presse-papiers en PNG sous macOS. Il y mettait un TIFF non compressé, que l'application
  qui colle gardait tel quel : 6,4 Mo pour une image de 1600 × 1000, contre 350 Ko en
  PNG — #19.

## [0.1.0] — 2026-11-19

### Ajouté

- Socle initial du projet, créé par Lineside.
- Analyses de CleanShot X et de Snagit, synthèse comparée et questions du brainstorming
  (`docs/analyse/`), proposition d'un outil commun en Rust (`docs/proposition.md`) — #1.
- Contrôle des liens internes des documents Markdown dans `scripts/verifier.sh` — #1.
- Déclaration de la forge et de la porte de fusion (`.claude/forge.md`,
  `.claude/verifier.toml`) — #1.
- Spécification du produit, issue du brainstorming du 2026-11-18 (`docs/specification.md`) ;
  réponses consignées dans la synthèse — #1.
- Licence `MIT OR Apache-2.0` : ADR 0003, `LICENSE-MIT`, `LICENSE-APACHE` — #1.
- Index du journal des décisions (`docs/adr/README.md`) — #1.
- Prototype jetable (`prototype/`) : sélection sur écrans figés, capture par ScreenCaptureKit
  et Windows Graphics Capture, vignette, glisser-déposer, saisie d'accents, rapport
  d'auto-diagnostic — #2.
- `scripts/verifier.sh` juge le code : tests, contrôle de types pour Windows et macOS,
  licences des dépendances — #2.
- Section « Contribuer » du README : la licence sous laquelle une contribution est reçue — #3.
- Espace de travail Cargo, et le cœur de l'outil (`coeur/`, paquet `ccraft-coeur`) : le
  document d'une capture annotée, son rendu — ligne, flèche, rectangle, ellipse, crayon,
  surligneur —, et les masques en aplat ou en mosaïque, qui ne lisent pas l'image qu'ils
  couvrent — #4.
- La ligne de commande `ccraft` (`cli/`) : `nouveau` écrit un document pour une image,
  `rendre` l'aplatit ; description en JSON et code de retour — #4.
- ADR 0004, un cœur sans dépendance système et un seul rendu ; ADR 0005, le format du
  document ; sa référence, `docs/format-document.md` — #4.
- `scripts/verifier.sh` juge aussi le code de l'outil, et refuse toute dépendance système
  dans le cœur — #4.
- L'annotation `texte` : une police embarquée, Inter 4.1 en Regular et Bold, façonnée par
  `harfrust` et dessinée par le cœur ; un caractère que la police n'a pas fait refuser le
  document. ADR 0006, et ADR 0007 — la version 1 du format reste ouverte jusqu'au premier
  exécutable distribué — #5.
- `scripts/verifier.sh` refuse une police sans licence déclarée, sous une licence non
  admise, ou sans le texte de sa licence — #5.
- Une version testable à chaque demande de fusion : le job `version-testable` du pipeline
  construit la ligne de commande pour macOS, Windows et Linux sur le runner du P720
  (`scripts/version-testable.sh`), avec une capture d'essai annotée (`essai/`) et l'image
  qu'elle doit donner ; artefacts réservés aux membres du projet — #5.
- L'éditeur prend l'allure d'un outil de la catégorie : une barre d'icônes — fichier et
  historique, outils, `Copier` —, une barre de réglages qui suit l'outil, une barre d'état ;
  thèmes clair et sombre qui suivent le système (`CAPTURE_CRAFT_THEME` les force) ; police
  Inter ; message en bandeau ; confirmation en fenêtre. Les icônes sont dessinées dans le
  code et font, au survol, le geste de leur outil — ADR 0009 — #7.
- La chaîne Capture → Édition → Stockage → Partage. L'application vit en tâche de fond, son
  icône dans la barre des menus ou la zone de notification, et se quitte depuis son menu ;
  une fenêtre d'accueil dit l'état du raccourci et ce qui a échoué. Le raccourci global —
  `⌘⇧4`, `Impr. écran` — fige les écrans, une fenêtre de sélection par écran, avec loupe et
  dimensions ; `Échap` annule. La capture passe par ScreenCaptureKit et Windows Graphics
  Capture, après vérification de l'autorisation ; des images toutes unies sont refusées ;
  sous Windows, un écran HDR est ramené à son blanc SDR. La capture entre dans la
  bibliothèque, `Images/Capture-Craft`, avec sa provenance, et une vignette paraît dans un
  coin : copier, glisser vers une autre application, annoter, fermer. Enregistrer dans
  l'éditeur met à jour l'image de la bibliothèque et la vignette. ADR 0010 et 0011 — #8.
- Le champ `provenance` du document : date, application, titre de la fenêtre — #8.
- `capture-craft --factice` : deux écrans inventés, de densités différentes, à la place de la
  capture — ce que fait toujours la version Linux — #8.
- La capture d'une fenêtre : `F` ou `Espace` dans la sélection, la fenêtre sous le pointeur
  s'éclaire, un clic la prend, et elle fait la provenance. Une barre des modes, en bas de
  l'écran, les montre et se clique. ADR 0013 — #9.
- Une icône pour l'application, dessinée dans le code : `.icns` dans le paquet macOS,
  ressource de l'exécutable Windows, icône de la fenêtre ; `version-testable.sh` refuse un
  exécutable Windows sans elle — #9.
- La fenêtre de la bibliothèque : les captures par mois, relues sur le disque, avec leurs
  aperçus ; la recherche sur l'application, la fenêtre et la date ; copier et glisser l'image
  aplatie, annoter, afficher dans le dossier ; la corbeille, qui prend les trois fichiers
  d'une capture, l'original d'abord ; les originaux restés sans leur image visible sont
  signalés, à restaurer ou à jeter. ADR 0014 — #10.
- La publication d'une version par un tag `vX.Y.Z` : le pipeline construit Windows et Linux
  sur le runner du P720, macOS sur un runner du Mac — signé Developer ID et notarisé —,
  dépose les trois archives, avec leur `LISEZMOI.txt` et les licences de leurs composants,
  dans le registre de paquets du projet, téléchargeables sans compte, et crée la release avec
  les notes du CHANGELOG. Le pipeline de chaque demande de fusion la rejoue à blanc. Les tags
  `v*` sont protégés. ADR 0015 — #11.
- Le site public (`site/`) : présentation jouée au défilement avec un essai de capture à la
  main, guide en huit étapes, page de téléchargement qui dit qu'aucune version n'est encore
  publiée, ce que sera celle de chaque système, et renvoie aux sources ; français et anglais ; construit par `site/construire.mjs`, sans
  dépendance ; contrôles `node --test site/test/`, lancés par `scripts/verifier.sh` ; mise
  en ligne sur le Caddy du homelab par `site/deploy/mise-en-ligne.sh`. ADR 0016 — #12.

### Corrigé

- La barre des menus paraissait en double après ⇧⌘4 : les fenêtres de sélection n'étaient
  élevées qu'aux premières passes, sans vérification. Elles sont posées au-dessus de tout,
  au cadre de leur écran, et un échec se dit — #9.
- Un clic dont l'appui et le relâché tombent dans la même passe — un tap du pavé tactile —
  ne prenait rien dans la sélection — #9.
- Un test de `ccraft` échouait sur un Mac, dont le système de fichiers ne distingue pas la
  casse ; il y éprouve désormais le cas réel. A-18 — #9.

- Prototype, avant ses essais : sous Windows, le processus se déclare conscient de la densité
  des écrans avant de capturer, et une capture refusée rend sa raison au lieu d'un faux
  délai ; les avertissements des bibliothèques entrent dans le rapport ; le rapport est
  réécrit à la sortie ; `Échap` annule la sélection depuis n'importe quelle fenêtre — #2.

- L'éditeur (`app/`, exécutable `capture-craft`), en egui : ouvrir une capture — fichier,
  document, image glissée ou collée —, y poser à la souris les huit annotations du cœur,
  les choisir, déplacer, supprimer, annuler, rétablir ; enregistrer le document, exporter
  et copier l'image annotée. ADR 0008 — #6.
- Le cœur rend sans relire l'image d'origine (`OrigineChargee`) et donne la boîte de chaque
  annotation (`Annotation::boite`) — #6.
- La version testable porte l'éditeur pour Windows et Linux ; `scripts/construire-sur-mac.sh`
  construit celui de macOS sur un Mac, par SSH, et l'y dépose — #6.

### Modifié

- `scripts/construire-sur-mac.sh` assemble `Capture-Craft.app` par
  `scripts/assembler-app-macos.sh`, le même assemblage que la version publiée — #11.
- L'interface prend la police du système — SF Pro sous macOS, Segoe UI sous Windows —,
  Inter à défaut et pour le texte des annotations ; l'accueil porte l'icône et range ses
  boutons à la façon du système ; le raccourci s'écrit ⇧⌘4, et le menu de l'icône le montre
  en équivalent clavier — #9.

- Le dépôt est public et s'appelle `yves/capture-craft` sur la forge — il avait été créé
  privé, sous le nom `yves/yves` — #3.
- `.gitignore` écarte `docs/historique/`, le journal brut des demandes, qui n'a pas sa place
  dans un dépôt public — #3.
- La version testable macOS a un identifiant fixe, `com.yg-devworks.capture-craft`, et se
  signe d'une identité stable, pour que l'autorisation d'enregistrer l'écran survive d'une
  version à l'autre ; elle demande macOS 14 et n'a pas d'icône dans le Dock tant que
  l'éditeur est fermé. ADR 0012 — #8.

### Supprimé

- Le prototype jetable de l'issue #2 (`prototype/`), retiré sans avoir été essayé : la
  capture est dans l'application. ADR 0010 — #8.
