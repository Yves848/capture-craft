# ADR 0022 — La pixelisation lit ce qu'elle couvre ; l'aplat et la mosaïque restent destructeurs

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : le motif `pixelisation` du masque (`coeur/src/document.rs`, `coeur/src/masque.rs`),
  l'ordre dans lequel le rendu le pose (`coeur/src/rendu.rs`), et la règle « un masque
  détruit l'information » de la [spécification, § 5.3](../specification.md#5-exigences-qui-ne-se-négocient-pas),
  qu'il amende. La zone que couvre un masque est l'objet de
  l'[ADR 0023](0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md).

## Contexte

L'issue #20 demande que « la fonction masque [propose] une pixelisation de la zone
sélectionnée ».

L'outil a déjà une « mosaïque » : des pavés dont les teintes sont tirées d'une graine, autour
d'une couleur ; elle a l'allure d'une pixelisation et rien de ce qu'elle couvre
([format](../format-document.md#le-masque)). C'est ainsi que la spécification, § 5.3, tient
sa promesse — « l'outil de masquage produit un aplat opaque ou une mosaïque non
reconstituable. Un flou qui se déchiffre n'est pas un masque et ne porte pas ce nom » — et
le test `ce_qui_est_sous_un_masque_n_influence_pas_l_image_aplatie` la vérifie : deux images
qui ne diffèrent que sous les masques donnent la même image aplatie, à l'octet.

Une vraie pixelisation fait la moyenne des pixels de chaque pavé. Elle garde la teinte
générale de ce qu'elle couvre — un visage reste un visage flou, un graphique garde ses
couleurs — et c'est ce qu'on lui demande. Elle en garde aussi la trace : un texte court
pixelisé se retrouve en essayant des candidats jusqu'à obtenir les mêmes pavés. La question a
été posée à Yves, ce risque dit ; il a choisi la vraie pixelisation (2026-11-20).

Le rendu pose les annotations dans l'ordre du document. Une pixelisation qui lit la toile à
sa place dans l'ordre lit ce que les annotations d'avant y ont mis, aplats compris. Mais un
aplat posé **après** elle et qui la chevauche ne peut plus rien pour les pixels qu'elle a déjà
moyennés : ce qu'il couvre a déjà déteint dans les pavés qu'il ne couvre pas. Mesuré dans une
copie jetable : sans précaution, la garde du masque échoue dès qu'une pixelisation est posée
sous un aplat qui la déborde.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un troisième motif de masque, `pixelisation`, qui moyenne la toile à sa place dans l'ordre, sans les pixels que couvriront les aplats et mosaïques posés après elle** | Ce que l'issue demande, avec les zones et la sélection des autres masques ; l'aplat et la mosaïque gardent leur garantie, quelle que soit la place des pixelisations autour d'eux, et la garde du masque continue de la vérifier | Une pixelisation ne détruit pas : le choix et son risque passent à l'utilisateur, que l'éditeur doit avertir. Le rendu d'un masque dépend désormais des masques qui le suivent | **retenue** |
| Garder la mosaïque comme seule « pixelisation » | La règle § 5.3 intacte, aucun code de plus | Ne répond pas à l'issue : la mosaïque efface la teinte de ce qu'elle couvre, ce qu'une pixelisation garde, et c'est ce qui était demandé | écartée : décision d'Yves |
| Une annotation à part, `pixelisation`, hors de l'outil de masquage — la lettre du § 5.3, qui refuse le nom de masque à ce qui se déchiffre | Le mot « masque » garderait son sens fort : tout ce qui s'appelle ainsi détruit | Un second outil aux mêmes zones, à la même sélection, au même rendu ; et l'issue la place dans la fonction masque, là où l'utilisateur la cherche | écartée : l'honnêteté se porte par le nom du motif et l'avertissement de l'éditeur, pas par un outil de plus |
| La pixelisation moyenne l'image d'origine, ou se pose après toutes les annotations | Plus simple : un seul passage, aucune dépendance aux masques suivants | Lire l'origine, c'est lire sous les aplats posés avant elle ; se poser après tout, c'est pixeliser les flèches et les textes posés par-dessus — et lire sous les aplats quand même | écartée : chacune fait fuir ce qu'un aplat couvre |
| Poser tous les aplats et mosaïques d'abord, les pixelisations ensuite | La garde tient sans exclusion | L'ordre du document ne dit plus ce qu'on voit : une pixelisation posée sur un aplat le brouillerait au lieu de rester dessous | écartée : change le sens de l'ordre pour un seul motif |

## Décision

Le masque a trois motifs : l'aplat et la mosaïque, qui ne lisent pas l'image, et la
pixelisation, qui donne à chaque pavé de `grain` pixels de côté, compté depuis le coin de sa
zone, la moyenne prémultipliée des pixels qu'il couvre sur la toile, à sa place dans l'ordre
des annotations, en excluant les pixels que couvrent les aplats et mosaïques posés après elle.
Un aplat ou une mosaïque ne laisse rien passer de ce qu'il couvre, même à travers une
pixelisation, avant ou après lui. La pixelisation demande la version 2 du format
([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)) et un grain
d'au moins 4 pixels.

## Conséquences

- **Ce que ça coûte** : l'outil de masquage propose un motif qui ne détruit pas. La
  spécification, § 5.3, le dit désormais, et l'éditeur l'écrit dans la bulle du bouton ;
  la mosaïque reste le motif par défaut. Le grain minimum de 4 pixels n'est qu'un plancher : à 4,
  un texte de corps courant reste à demi lisible ; il ne protège rien de ce qu'un grain plus
  gros ne protège déjà mal.
- **Ce que ça coûte aussi** : le rendu d'un masque n'est plus local — `dessiner` reçoit les
  annotations qui suivent. Une annotation future qui détruirait (un « caviardage » d'une
  autre forme) devra entrer dans `GenreMasque::detruit`, sans quoi les pixelisations
  posées avant elle la contourneraient en silence ; la garde du masque, qui place des
  pixelisations sous et sur les aplats, échouerait alors. Mesuré sur une image de
  5 120 × 2 880, le rendu passe de 136 ms à environ 200 ms pour une pixelisation qui en
  couvre 12,7 millions de pixels.
- **Ce que ça ferme** : changer la moyenne — l'arrondi, l'origine des pavés, le traitement
  de la transparence — change l'image des documents existants : c'est un changement de
  version, comme pour la mosaïque.
- **Ce qui la remettrait en cause** : un besoin de pixeliser *et* de garantir qu'on ne
  reconstitue rien — une pixelisation de pavés quantifiés, ou bruitée — serait un quatrième
  motif, et non une retouche de celui-ci ; une pixelisation qui ne doive lire que l'image
  d'origine, annotations ignorées, demanderait de revoir l'exclusion.
