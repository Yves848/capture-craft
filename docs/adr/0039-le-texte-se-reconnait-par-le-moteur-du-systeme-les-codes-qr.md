# ADR 0039 — Le texte se reconnaît par le moteur du système, les codes QR et l'ordre des lignes par le cœur

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** : le mode *Texte* de la sélection (issue #35) — la lecture d'une zone
  (`app/src/lecture/`), le rangement des lignes, le rognage du fond et les codes QR
  (`coeur/src/lecture.rs`), la langue dans la configuration, qui ouvre sa version 6
  (`coeur/src/configuration.rs`). Tranche le point 5 de l'[ADR 0002](0002-architecture.md),
  le dernier ouvert de l'architecture (A-3).

## Contexte

L'architecture laissait un point ouvert : le moteur de reconnaissance de texte
([ADR 0002](0002-architecture.md), point 5 ; spécification, § 7). La
[proposition](../proposition.md#3-le-texte-reconnu) recommandait celui du système, sans
essai. L'issue #35 en fait un mode de la sélection : une zone tracée devient du texte dans le
presse-papiers, avec ses sauts de ligne ou sur une seule ligne, et une zone qui montre un code
QR donne son contenu, par le même geste.

Trois exigences de la spécification bornent le choix :

- **§ 5.1** — le même outil partout, avec une seule entorse admise : la qualité de la
  reconnaissance dépend du moteur du système ;
- **§ 5.5** — une langue de reconnaissance absente se dit, et ne rend pas de résultat
  plausible et faux ;
- **§ 5.7** — pas de modèle à télécharger pour fonctionner.

Ce que les systèmes offrent, vérifié sur leurs liaisons Rust déjà admises :

- **macOS** : Vision, `VNRecognizeTextRequest` (crate `objc2-vision` 0.3), qui détecte la
  langue depuis macOS 13. L'application demande macOS 14
  (`scripts/assembler-app-macos.sh:68`). Vision lit aussi les codes-barres
  (`VNDetectBarcodesRequest`).
- **Windows** : `Windows.Media.Ocr` (crate `windows` 0.62, déjà présente). Il ne lit que les
  langues dont la reconnaissance est installée, ne détecte pas la langue d'un texte, et refuse
  une image plus grande que `MaxImageDimension`. **Aucune API de Windows ne décode un code QR
  dans une image** : le lecteur de `Windows.Devices.PointOfService` lit un scanner ou le flux
  d'une caméra, pas un bitmap.
- **Linux** : aucun moteur du système.

Chaque moteur rend des lignes et leur cadre dans son propre ordre. Vision rend souvent une
rangée en morceaux, comme les cellules d'un tableau ou un libellé et sa valeur, chacun avec un
cadre décalé d'un pixel ou deux.

Une mesure de Vision sur le Mac (macOS 27.0.1), avec un texte dessiné par le cœur :

- « un petit texte », en 14 px, se lit dans une image de 400 × 100. Dans 800 × 500, il rend
  « a xet ited un ». Dans 1600 × 1000, il ne rend rien. Imposer la langue n'y change rien.
- Un écran plein de texte se lit, lui : en 3024 × 1964, 40 lignes à 26 px donnent 39 lignes
  justes.

Vision perd donc un texte court dans une grande zone vide.

## Options pesées

**Le moteur du texte.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le moteur du système : Vision, `Windows.Media.Ocr`** | Rien à embarquer, rien à télécharger. Les langues du système. Vision est le moteur de CleanShot X et de l'app Photos. Le code de chaque système est mince | Deux qualités. Windows ne devine pas la langue, et ne lit que celles installées. Rien sous Linux. Le code de Windows ne se vérifie ici qu'en types | **retenue** |
| `ocrs`, en Rust pur, dans le cœur | Un seul moteur, donc un seul résultat, Linux compris. Il s'éprouve dans les tests du P720 | Il se dit lui-même en aperçu, ne lit que l'alphabet latin, et son modèle doit être embarqué ou téléchargé (§ 5.7). Sa qualité face à Vision n'a pas été mesurée | écartée : l'alphabet latin seul et le modèle à porter suffisent |
| Tesseract | Mûr, une centaine de langues, les trois systèmes | Une bibliothèque C++ et Leptonica à construire et livrer sur chaque système. Un fichier de données par langue, de plusieurs dizaines de Mo, à livrer avec l'outil. Sa qualité n'a pas été mesurée ici | écartée : ce qu'il faut livrer, sur chaque système |

**Les codes QR.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`rqrr`, dans le cœur, sur les trois systèmes** | Un seul lecteur, un seul résultat. Il s'éprouve sous Linux, sans dépendance système (ADR 0004). MIT ou Apache-2.0. Sans sa fonction `image`, il ne tire que de petites crates | Les codes QR seulement. Moins tolérant que Vision sur un code photographié ou abîmé, ce qu'un écran ne produit guère | **retenue** |
| Vision sous macOS, rien sous Windows | La qualité d'Apple, tous les codes-barres | Windows n'a pas de décodeur : il faudrait de toute façon un lecteur tiers, et deux lecteurs donneraient deux résultats (§ 5.1) | écartée |
| `rxing`, portage de ZXing | Tous les codes-barres : EAN, Data Matrix, PDF417… | Un arbre de dépendances bien plus lourd. L'issue ne demande que les codes QR | écartée : à reprendre si d'autres codes sont demandés |

**L'ordre des lignes.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le cœur range les lignes en rangées**, de haut en bas puis de gauche à droite | Un même écran donne la même forme de texte sur les deux systèmes. Les morceaux d'une rangée se rejoignent. Le rangement s'éprouve sous Linux | Une règle à tenir : deux cadres sont de la même rangée si leur chevauchement vertical couvre la moitié du plus petit. Chaque rangée garde la bande de son premier élément, sans quoi un texte penché s'y replierait de proche en proche | **retenue** |
| L'ordre du moteur | Rien à écrire | Vision et Windows ne rangent pas de même. Les cellules d'un tableau sortent en colonne. Rien ne s'éprouve hors du Mac et du PC | écartée |

## Décision

Le texte d'une zone se reconnaît par le moteur du système — Vision sous macOS,
`Windows.Media.Ocr` sous Windows ; Linux n'en a pas, et la lecture le dit. Ses codes QR se
lisent dans le cœur, par `rqrr`, et passent avant le texte. Le cœur range les lignes que rend
le moteur en rangées, puis les écrit avec leurs sauts de ligne, ou sur une seule ligne quand
⇧ est tenue en lâchant.

Trois règles accompagnent la décision :

- **Le cœur rogne le fond uni avant le moteur** (`cadre_du_texte`). Le fond est la couleur la
  plus fréquente sur le bord de la zone ; on garde le contenu et une marge de 16 px. Mesuré :
  rogné, « un petit texte » se lit dans les trois tailles.
- **La marge des codes prend le clair du code.** Le cœur ajoute 24 px autour de l'image, sans
  quoi un petit code tracé au ras ne se trouve pas. Cette marge prend la couleur la plus
  claire du bord, dans les couleurs de la passe, droite ou inversée. Mesuré sur des codes au
  ras, modules de 1 à 8 px :
  - une marge blanche ratait tous les codes gris et tous les codes clairs sur sombre ;
  - la couleur du bord les lit tous.
- **La langue se règle dans la configuration**, en version 6 : `texte_reconnu.langue`, un
  code ISO 639. Absente, Vision détecte la langue de chaque texte, et Windows prend la
  première langue de l'utilisateur qu'il sait lire. Une langue que le système ne lit pas se
  dit, avec celles qu'il lit, et rien n'est copié.

## Conséquences

- **Ce que ça coûte** :
  - La qualité diffère d'un système à l'autre : l'entorse que nomme le § 5.1.
  - Le code de Windows n'est vérifié qu'en types, jusqu'à l'essai sur le PC d'Yves.
  - Windows ne devine pas la langue : un texte anglais, lu avec un profil français, passe par
    le moteur français.
  - Sous Linux, seuls les codes QR se lisent.
  - Le rangement mêle deux colonnes rangée par rangée : il faut tracer une colonne à la fois.
  - Le rognage ne vaut que sur un fond uni. Sur une photo ou un dégradé, il ne rogne rien, et
    la perte que mesurait le contexte peut revenir.
- **Ce que ça ferme** :
  - D'autres codes-barres demanderaient un autre lecteur.
  - Changer la règle des rangées change d'un coup le texte des deux systèmes : c'est voulu,
    mais aucun moteur n'amortit l'écart.
- **Ce qui la remettrait en cause** :
  - Un `Windows.Media.Ocr` trop faible sur l'écran d'Yves.
  - Linux devenu une cible de capture : la question d'`ocrs` ou de Tesseract reviendrait.
  - Un besoin réel de lire des colonnes, qui demanderait de les détecter.

## Suites

- Le § 5.1 de la spécification veut aussi que le texte soit reconnu une fois, à la capture,
  et conservé avec elle, pour la recherche dans la bibliothèque. Ce n'est pas fait ici : le
  mode *Texte* ne range rien. Cette recherche passera par la même lecture.
- Sous Windows, une image plus grande que `MaxImageDimension` est réduite plutôt que découpée
  en tuiles. Une zone d'un seul écran n'atteint pas cette limite ; une capture défilante
  l'atteindrait (risque 10 de la proposition).
