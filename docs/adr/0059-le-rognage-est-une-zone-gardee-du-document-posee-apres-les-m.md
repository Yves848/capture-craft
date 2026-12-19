# ADR 0059 — Le rognage est une zone gardée du document, posée après les masques

- **Date** : 2026-12-19
- **Statut** : accepté
- **Portée** : le format du document (`coeur/src/document.rs`, version 10), le rendu
  (`coeur/src/rendu.rs`), l'assemblage (`coeur/src/assemblage.rs`) et l'outil « Recadrer » de
  l'éditeur. Complète l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md),
  qui laissait l'éditeur sans poignées faute de rognage, et l'[ADR 0018](0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md),
  qui pose le cadre en dernier.

## Contexte

Yves a validé les éléments retenus de l'outil de capture d'Omarchy (issue #83) avec un ajout :
recadrer l'image dans l'éditeur, par des poignées. Le rognage était dans la spécification, et
l'entrée A-11 d'`AMELIORATIONS.md` laissait sa place par rapport aux masques à trancher avant le
code.

Ce qui est en place borne la réponse :

- les coordonnées d'un document sont des pixels de l'image d'origine (ADR 0005), et cette image
  est vérifiée par son empreinte ;
- une loupe lit l'image sous elle, parfois loin de sa lentille ; une pixelisation lit ce qu'elle
  couvre ; un projecteur voile tout le reste ;
- l'original reste dans la bibliothèque, à l'écart de l'image qu'on partage (ADR 0011).

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un champ `rognage` du document : la zone gardée, en pixels de l'image d'origine, découpée après les annotations et les masques, avant le filigrane et le cadre** | Le recadrage se reprend et s'agrandit après coup ; aucune coordonnée ne bouge ; loupe, pixelisation et projecteur rendent les mêmes pixels, rognés ou non | Une version 10 du format, que les versions publiées refusent ; l'image affichée ne commence plus au coin de l'origine, et tout ce qui confondait les deux est à revoir | **retenue** |
| Une nouvelle image d'origine, rognée, comme un assemblage (ADR 0036) | Aucun changement du format : les versions publiées lisent le document | On ne retrouve pas ce qu'on a coupé, une fois la capture refermée ; une loupe dont le détail est coupé, un masque à cheval sur le bord ne se décalent pas ; un masque en ellipse coupé n'a pas d'écriture | écartée : c'était la plus tentante, par sa compatibilité |
| Rogner l'origine avant les annotations | Le rendu ne travaille que sur ce qui reste | Une loupe lirait une zone qui n'existe plus ; la moyenne d'une pixelisation changerait avec le bord | écartée |
| Rogner en tout dernier, cadre compris | Un seul geste pour tout ce qui sort | Couperait le cadre au lieu de le refaire autour de ce qui reste, et pourrait couper le filigrane | écartée |

Pour l'éditeur, des poignées toujours présentes autour de l'image, comme sur l'image de
référence, étaient l'autre choix. Une capture déjà recadrée ou encadrée change de taille à
l'écran au moment où l'on saisit la poignée, puisqu'il faut montrer ce qui est coupé : l'image
fuirait sous le pointeur. Un outil montre l'image entière d'abord, et les poignées ensuite.

## Décision

**Recadrer ne détruit rien : le document garde une zone, `rognage`, que le rendu découpe après
les annotations et les masques, avant le filigrane et le cadre.**

- La zone est un rectangle de pixels entiers, tout entier dans l'image d'origine, d'un pixel au
  moins. Un document qui en porte une s'écrit en version 10.
- L'éditeur a un outil « Recadrer » (touche `X`). Il montre l'image entière, ce qui est coupé
  sous un voile, et huit poignées ; un glisser dans la zone la déplace, un glisser dehors en
  trace une autre. Les autres outils montrent l'image recadrée.
- **Les bords de l'image, pour l'aimant, l'alignement et la place d'une annotation neuve, sont
  ceux de ce qui reste.** Un masque, lui, reste borné par l'image d'origine.
- **Une capture recadrée s'accole telle qu'on la voit.** Ses annotations restent modifiables si
  elles tiennent toutes dans la zone gardée ; sinon elles entrent dans l'image, et l'éditeur le
  dit.
- `ccraft reperer` montre la zone gardée, graduée en pixels de l'image d'origine.

## Conséquences

- **Ce que ça coûte** :
  - Un document recadré n'est lu ni par la 0.15.1 ni avant : elles le disent, et ne le rendent
    pas.
  - Le rendu dessine l'image entière avant d'en garder une part : recadrer ne l'accélère pas.
  - Une annotation hors de la zone gardée existe sans se voir. L'outil « Recadrer » la montre ;
    les autres non.
- **Ce que ça ne fait pas** : effacer. L'image d'origine garde ce qui est coupé, et la
  recherche de la bibliothèque le lit encore, comme ce que cachent les masques (ADR 0048).
  L'image enregistrée, copiée ou exportée ne le contient pas.
- **Ce que ça ferme** : la découpe de bande — retirer le milieu d'une capture — demandera une
  autre écriture. `rognage` ne garde qu'un rectangle.
- **Ce qui la remettrait en cause** : un besoin de partager le document avec son original sans
  ce qui est coupé. Il faudrait alors refaire l'original, la deuxième option.
