# ADR 0049 — Le masquage assisté propose des mots entiers que le cœur reconnaît à leurs motifs dans la lecture du système

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : le masquage assisté de l'éditeur (issue #62) — les motifs et les zones
  (`coeur/src/masquage_assiste.rs`), les mots d'une ligne lue (`MotLu`, champ `mots` de
  `LigneLue`, `coeur/src/lecture.rs`) que les deux moteurs doivent remplir
  (`app/src/lecture/macos.rs`, `app/src/lecture/windows.rs`), le panneau
  (`app/src/masquage_assiste.rs`) et la pose des masques (`Edition::masquer_les_zones`,
  `app/src/modele.rs`). Le format du document ne change pas.

## Contexte

La spécification promet, au § 4.1 : « sur le texte reconnu dans l'image, l'outil propose de
masquer adresses IP, courriels, jetons et numéros, par motifs ». L'issue #62 en précise le
contrat : on coche ce qu'on masque, rien n'est masqué sans être montré d'abord, chaque masque
est un aplat ou une mosaïque ordinaire qui s'annule, le bouton ne dit jamais « tout est
masqué », et sous Linux il dit qu'il n'y a pas de moteur.

La lecture existe depuis l'[ADR 0039](0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md) :
Vision sous macOS, `Windows.Media.Ocr` sous Windows, rien sous Linux. Elle rendait **un cadre
par ligne** (`LigneLue { texte, cadre }`), assez pour ranger les lignes, pas pour masquer un
secret : sur « alerte envoyée à exploitation@exemple.test », le cadre de la ligne couvre aussi
« alerte envoyée à », que la capture doit garder lisible.

Ce que les moteurs savent rendre de plus fin n'est pas le même :

- **Vision** donne le cadre de toute plage de caractères d'un candidat
  (`VNRecognizedText.boundingBoxForRange:error:`), donc d'un mot comme d'une partie de mot ;
- **`Windows.Media.Ocr`** ne donne que le cadre de chaque mot (`OcrWord.BoundingRect`) ; une
  partie de mot n'a pas de cadre.

Les secrets ne sont pas des entités que les systèmes savent nommer en commun : sous macOS,
`NSDataDetector` reconnaît téléphones, liens et adresses postales, pas une adresse IP ni un
jeton ; parmi les API de Windows que lie le crate `windows` déjà admis, nous n'en connaissons
aucune qui le fasse. Et la spécification demande le même outil partout (§ 5.1), avec pour
seule entorse la qualité de la reconnaissance.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Le moteur rend chaque mot et son cadre ; le cœur cherche les secrets par motifs dans le texte des mots joints, et propose l'union des cadres des mots qui en portent un, une marge autour | Les mêmes propositions sous macOS et Windows pour un même texte lu ; les motifs et les zones s'éprouvent sous Linux, sans moteur ; la plus fine unité que les deux moteurs rendent | Un secret collé à son étiquette fait masquer le mot entier : `mdp=hunter2`, `<jean@exemple.test>` ; un champ de plus dans `LigneLue`, que chaque moteur doit remplir | **retenue** |
| La zone exacte du secret, au caractère près, par `boundingBoxForRange` | Sous macOS, `mdp=` resterait lisible devant un `hunter2` masqué | Sous Windows, impossible : pas de cadre sous le mot. Deux comportements pour un même texte (§ 5.1), et des essais de zone qui ne vaudraient que sur un système | écartée : le gain — quelques lettres d'étiquette lisibles — ne paie pas un outil différent par système |
| Les détecteurs du système, `NSDataDetector` sous macOS | Aucun motif à écrire ni à maintenir pour les téléphones et les liens | Ni adresse IP ni jeton ; rien d'équivalent connu sous Windows ; des listes de genres différentes par système ; rien d'éprouvable sous Linux | écartée : ne couvre pas la moitié des genres promis |
| Garder un cadre par ligne, et placer le secret dans la ligne en proportion de ses caractères | Aucun changement des moteurs ni de `LigneLue` | Une police proportionnelle place mal les bouts : un `W` large, un `i` étroit, et le masque laisse lisibles les derniers caractères d'un jeton — sans que rien ne le signale | écartée : c'est la panne silencieuse que l'outil existe pour éviter |
| Masquer d'office tout ce qui est trouvé, comme un bouton « tout masquer » | Un clic au lieu de cocher | L'issue l'interdit : rien sans être montré. Un faux positif détruirait une partie de la capture qu'on voulait montrer | écartée |

La deuxième option était la plus tentante : sous macOS, elle masquerait exactement le secret,
et Vision la rend possible en une ligne. Elle a été écartée parce que la même capture lue sur
le PC d'Yves donnerait d'autres zones : sous Windows, la plus petite unité est le mot. Masquer
le mot entier coûte une étiquette (`mdp=`, `token=`) ; laisser un bout de secret coûterait le
secret.

## Décision

Le moteur du système rend les mots de chaque ligne lue et leurs cadres (`LigneLue::mots`) ; le
cœur (`ccraft_coeur::proposer`) y trouve courriels, adresses IP, jetons et mots de passe,
numéros de téléphone, de carte et IBAN par motifs, et propose pour chacun la zone des **mots
entiers** qui le portent, une marge autour ; l'éditeur montre ces zones décochées, et ne pose
qu'à la demande, d'un seul pas d'historique, un aplat ou une mosaïque ordinaire sur celles qu'on
a cochées.

## Conséquences

- **Ce que ça coûte** : un secret collé à son étiquette fait masquer l'étiquette avec lui. Un
  moteur qui ne rend pas les mots d'une ligne — Vision qui refuse le cadre d'une plage — laisse
  `mots` vide, et la ligne entière compte pour un mot : le masque couvre plus, jamais moins,
  sans erreur affichée. Les motifs sont des heuristiques, à éprouver chacun contre ses faux
  positifs (une version n'est pas une IP, une date suivie d'une heure n'est pas un téléphone,
  un chemin n'est pas un jeton) : chaque genre ajouté apporte ses essais. Les faux négatifs,
  eux, sont muets par nature — un secret que la lecture ne voit pas, ou qu'aucun motif ne
  reconnaît, n'est pas proposé ; le panneau le rappelle toujours, et aucun texte ne dit que
  tout est masqué.
- **Ce que ça ferme** : masquer une partie d'un mot ; s'appuyer sur un détecteur propre à un
  système. Le contrat de `LigneLue` porte désormais ses mots : un futur moteur — un moteur
  local pour Linux — doit les rendre, ou ses masques couvriront des lignes entières. Sous
  Linux, pas de masquage assisté tant qu'il n'y a pas de moteur, et la spécification refuse un
  modèle à télécharger (§ 5.7).
- **Ce qui la remettrait en cause** : un moteur qui rendrait, sur les deux systèmes, des
  cadres fiables au caractère près ; ou des listes que les faux positifs noient à l'usage — les
  essais d'Yves sur ses vraies captures le diront (A-51).

Deux choix de détail en découlent, consignés ici parce qu'ils se reposeront :

- **On lit l'image d'origine, pas l'image annotée** : le texte d'une annotation n'est pas un
  secret de la capture, et un secret déjà sous un aplat ou une mosaïque se reconnaît sans être
  relu (`deja_masquee`), pour être compté à part plutôt que reproposé. Une pixelisation n'y
  compte pas : elle garde la teinte de ce qu'elle couvre
  ([ADR 0022](0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md)).
  « Sous un masque » veut dire : l'**encre** des mots — ce qui, dans le cadre que le moteur
  leur donne, se détache du fond — est couverte. Le cadre seul ne suffit pas : sur l'image de
  l'essai, Vision le fait déborder l'encre de 1 à 4 pixels, et les trois masques tracés à la
  main sur ses secrets, qui serrent les lettres, auraient passé pour ne rien couvrir. L'encre
  ne se cherche pas au-delà du cadre : deux pixels de plus y prenaient le deux-points qui
  précède le jeton.
- **Le panneau ne propose que la mosaïque et l'aplat**, la mosaïque d'abord ; il part du motif
  des réglages de l'outil masque, et une pixelisation y devient une mosaïque : ces masques sont
  proposés pour détruire (spécification, principe 3).
