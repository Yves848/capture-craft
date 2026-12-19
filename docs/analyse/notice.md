# La notice — ce qu'il faut à Capture-Craft pour un manuel, un guide, un mode opératoire

- **Date :** 2026-11-21 (issue #44)
- **S'appuie sur :** l'[analyse de l'application CleanShot X](cleanshot-x-application.md),
  l'[analyse de Snagit](snagit.md) et la [synthèse](synthese.md), qui portent leurs sources et
  ce qui n'a pas été vérifié. Rien n'est repris ici qui n'y soit déjà sourcé.
- **Mène à :** l'[ADR 0037](../adr/0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md)
  pour ce qui est fait, et à l'entrée A-39 d'[AMELIORATIONS.md](../../AMELIORATIONS.md) pour
  ce qui reste.

## Ce qu'une page de notice demande à une capture

Une capture de ticket prouve. Une capture de notice **guide** : celui qui la lit doit savoir,
sans le texte autour, où regarder et quoi faire. Six besoins, dans l'ordre où le lecteur les
rencontre :

1. **Mener l'œil** à l'endroit qui compte, et éteindre le reste.
2. **Dire le geste** au plus près de ce qu'il vise : « cliquez ici ».
3. **Numéroter** quand il y a plusieurs gestes.
4. **Rendre lisible** un détail trop petit à l'échelle de la page.
5. **Retirer** ce qui n'a pas sa place : un secret, une zone hors sujet, une fenêtre trop haute.
6. **Garder la même allure** d'une page à l'autre, et **assembler** les pages en un guide.

## Où en est Capture-Craft

« Fait » est vérifié dans le code de cette branche le 2026-11-21. Les voies #34 à #37 sont en
cours en parallèle : ce qu'elles apportent n'est pas encore sur `main`.

| Besoin | CleanShot X | Snagit | Capture-Craft | Où |
|---|---|---|---|---|
| Mener l'œil | projecteur, rectangle ou ellipse | projecteur, sous macOS seulement | **fait** : projecteur, rectangle ou ellipse, trois densités | #44 |
| Désigner | flèche droite, courbe, double | flèches nombreuses | fait : flèche courbe, double | #43 |
| Dire le geste | texte encadré | **bulles** | **fait** : la bulle, un texte encadré qui pointe | #44 |
| Numéroter | compteur | outil Étape | fait : étape numérotée | #17 |
| Rendre lisible | — | **loupe** | **fait** : loupe ×2 à ×4, rectangle ou ronde | #44 |
| Retirer un secret | pixeliser, noircir | flou, expurgation assistée | fait : aplat, mosaïque, pixelisation | #20 |
| Retirer une bande | — | **Cut Out** | absent | A-11 |
| Rogner dans l'éditeur | avec aimantation | oui | **fait** : par huit poignées, l'image entière gardée | #83 |
| Même allure, cadre | fond préréglé, posé d'office | gabarits | fait : sept styles de cadre, dont le **fond dégradé** | #18, #42, #44 |
| Même allure, objets | couleurs favorites, ombre des objets | **styles enregistrés, thèmes** | absent | spécification § 4.1 |
| Assembler | dépôt sur un bord | gabarits | en cours | voie #37 |
| Un raccourci par usage | — | préréglages | en cours | voie #34 |
| Texte d'un écran | reconnaissance | reconnaissance, édition | en cours | voie #35 |
| Référence sous les yeux | image épinglée | — | en cours | voie #36 |
| Exporter un guide | — | Step Capture, Markdown sous macOS seulement | absent | spécification § 4.2 |
| Écrire le guide pendant le geste | — | Step Capture | plus tard | spécification § 4.3 |

## Pourquoi ces quatre-là d'abord

Le projecteur, la loupe, la bulle et le fond dégradé ont été pris ensemble, pour trois raisons :

- **Ils ne dépendent de rien d'autre.** Pas de moteur de reconnaissance à choisir (A-3), pas de
  code propre à un système, pas de voie en cours à attendre. Ce sont des dessins du cœur,
  rendus aux mêmes octets par l'éditeur et par `ccraft`.
- **Ils ouvrent une seule version du format.** Chacun ajoute au document ; les livrer ensemble
  fait une version 4 au lieu de quatre (ADR 0037).
- **Ils couvrent les besoins 1, 2 et 4,** ceux qui font d'une capture une page qui guide. Le
  besoin 5 l'était déjà pour les secrets ; le 6 attend les voies en cours.

## Deux pannes silencieuses, à dire à qui s'en sert

- **Le voile d'un projecteur n'est pas un masque.** Il assombrit ; ce qu'il couvre se lit
  encore, surtout au voile léger. Un secret hors de la zone éclairée doit recevoir un aplat
  ou une mosaïque, comme ailleurs. Le skill des agents le dit, et `essai/A-ESSAYER.md` le fait
  vérifier.
- **Une loupe déplacée loin de son détail** montre toujours ce détail, pas ce qui est sous
  elle. C'est voulu, mais une lentille tirée par mégarde sur une autre zone laisse croire
  qu'elle agrandit ce qu'elle couvre. Choisie, la loupe cerne de pointillés le détail qu'elle
  agrandit : vu sur l'écran virtuel du P720.

## Ce que je recommande ensuite, dans l'ordre

1. **Les styles enregistrés et les thèmes.** Un manuel de vingt pages exige la même bulle et
   le même voile partout. C'est le troisième point fort de Snagit, et ce qui manque à
   CleanShot X pour tenir une charte. L'ombre portée des annotations y trouve sa place. Ils
   demandent une version 6 de la configuration : à trancher par un ADR avant le code.
2. **La découpe de bande.** Les captures d'une notice sont souvent trop hautes. Le rognage est
   fait (issue #83) : il se pose après les masques, sur l'image d'origine gardée entière
   ([ADR 0059](../adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md)).
   Reste la découpe (A-11).
3. **Exporter un mode opératoire en Markdown** : les captures assemblées (voie #37), leurs
   étapes, le texte qui les accompagne. Ni CleanShot X ni Snagit sous Windows ne le font, et
   la destination Markdown est déjà dans la spécification (§ 4.2).
4. **Plus tard** : Step Capture, *Simplify*, le papier peint et les rapports d'aspect
   imposés. Ils restent au § 4.3 de la spécification.

## Ce qui n'a pas été vérifié

- Les quatre ajouts n'ont été vus que sur un écran virtuel du P720, pas sur l'écran du Mac ni
  sur celui du PC.
- La comparaison avec CleanShot X et Snagit repose sur leurs analyses, faites sur leur
  documentation et, pour CleanShot X, sur l'application installée sur le Mac. Je ne me suis
  servi d'aucun des deux.
