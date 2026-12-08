# ADR 0053 — Ctrl tenue, la capture va au presse-papiers seulement ; sa vignette la garde en mémoire le temps d'un délai

- **Date** : 2026-12-08
- **Statut** : proposé
- **Portée** : la capture faite pour le presse-papiers (issue #73) : sa prise dans la
  sélection (`app/src/selection.rs`) et la suite (`app/src/chaine.rs`) ; la capture en
  mémoire (`app/src/volante.rs`) ; sa vignette (`app/src/pile.rs`, `app/src/carte.rs`) ;
  l'éditeur qui l'ouvre (`app/src/appli.rs`) ; son rangement à la demande
  (`app/src/bibliotheque.rs`) ; le champ `vignette.delai_du_presse_papiers`, version 8 de la
  configuration (`coeur/src/configuration.rs`). Amende l'[ADR 0035](0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)
  sur un point : « la bibliothèque prend toujours la capture ».

## Contexte

Toute capture entre dans la bibliothèque : la spécification le dit au parcours (§ 3, point 3 :
« la capture est déjà dans la bibliothèque »), l'ADR 0035 en fait une règle (« enregistrer
n'est pas une action, c'est ce qui arrive toujours »), et la bibliothèque est permanente :
« rien ne s'efface de soi-même » (§ 4.1).

L'issue #73 demande l'inverse pour certaines captures : une image prise pour être collée tout
de suite, dans un message ou un ticket, n'a rien à faire sur le disque. On l'annote encore si
on veut, mais le résultat va au presse-papiers seulement, sauf si on l'enregistre
explicitement. Le choix se fait **au moment de la capture**, Ctrl tenue avant de la finir. Une
vignette propose alors d'annoter, et se ferme après un délai (5 s par défaut) si l'éditeur n'a
pas été appelé.

Tout le reste de l'application suppose une capture déjà rangée. La vignette tient une
`Entree` de la bibliothèque, l'éditeur ouvre un fichier, le glisser-déposer donne un chemin,
et « rouvrir la dernière » relit un document. Enfin, la version 7 de la configuration est figée
par la 0.11.0 (AGENTS.md) : un délai réglable ouvre la version 8.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La capture reste en mémoire, copiée à la fin de la sélection ; sa vignette, qui ne prend pas le clavier, offre Annoter et Enregistrer, et se ferme au bout du délai ; l'éditeur l'ouvre en mémoire ; seul Enregistrer écrit, dans la bibliothèque, sous le nom qu'elle y aurait eu** | Rien n'entre dans la bibliothèque qu'on n'a pas demandé, même si l'application s'arrête en route. ⌘V ou Ctrl+V colle tout de suite dans l'application d'avant. Enregistrer donne la même capture qu'une capture ordinaire : provenance, cadre, original, document | Une seconde sorte de capture dans la vignette (`Origine::Volante`) et dans l'éditeur (`Source::Volante`) : chaque geste dit ce qu'il fait pour elle. Sous macOS, une vignette sans le clavier ne voit le pointeur que par une zone de suivi | **retenue** |
| Ranger la capture comme toujours, et l'effacer à l'échéance si on n'y a pas touché | La plus tentante : vignette, éditeur, glisser et rouvrir marchent déjà sur un fichier, rien à dédoubler | Elle écrit le fichier que l'issue demande de ne pas écrire. Une application quittée ou tombée avant l'échéance le laisse dans la bibliothèque, sans que rien le dise. L'effacement passe par la corbeille (ADR 0014), qui se remplit de captures que personne n'a voulu garder, ou la contourne, et c'est une seconde manière de supprimer. Et la bibliothèque s'effacerait d'elle-même | écartée |
| La même chose dans un dossier temporaire hors de la bibliothèque | La bibliothèque reste intacte | Le même reste après un arrêt, dans un dossier qu'on ne regarde pas. L'éditeur enregistrerait là, et non dans la bibliothèque | écartée |
| Une action « presse-papiers seul » dans `apres_capture` ou dans un préréglage, dans le modèle de l'ADR 0035 | Ni geste ni version de format : le choix tient dans la configuration | Le choix se fait d'avance, pour toutes les captures d'un raccourci, et l'issue le veut capture par capture. Il faut un second raccourci global pour l'avoir à côté des captures rangées | écartée ; elle reste possible plus tard, en plus du geste |
| Une vignette qui prend le clavier, comme les autres | Le survol marche sous macOS sans rien de plus | Le premier ⌘V ou Ctrl+V après la capture va à Capture-Craft au lieu de l'application où l'on colle : le geste perd ce qu'il apporte | écartée |

## Décision

**Ctrl tenue au moment où la capture se prend fait une capture pour le presse-papiers
seulement.** C'est ⌃ sous macOS et Ctrl ailleurs, lue au relâché de la souris ou à Entrée,
pour une zone, une fenêtre ou un écran. Le mode Texte l'ignore.

- **Rien ne s'écrit.** L'image est copiée, filigrane compris s'il est posé à la copie. Elle
  reste en mémoire, dans une vignette qui ne prend pas le clavier et qui offre Annoter,
  Enregistrer, Enregistrer sous et Copier. Seul s'écrit, sous macOS et Windows, le fichier que
  toute copie pose dans `Capture-Craft/copies`, dans les caches du système, pour les
  destinations qui ne prennent qu'un fichier
  ([ADR 0029](0029-copier-pose-l-image-et-un-fichier-ecrit-pour-chaque-copie.md)). La copie
  suivante l'efface.
- **Le délai.** La vignette se ferme d'elle-même au bout de `vignette.delai_du_presse_papiers`
  secondes : 5 par défaut, de 1 à 60. Ce champ est la version 8 de la configuration ; au
  défaut, il ne s'écrit pas. La survoler suspend le délai. Une copie refusée, ou un
  avertissement, la garde ouverte. Fermée, elle ne se rouvre pas.
- **Les actions et préréglages** ne s'appliquent pas à une capture Ctrl tenue : c'est toujours
  la copie et la vignette.
- **Dans l'éditeur.** Enregistrer la range dans la bibliothèque, dans le projet en cours, sans
  dialogue et sous un nom libre. En partir sans l'avoir rangée copie l'image annotée si le
  presse-papiers ne l'a pas déjà ; si cette copie est refusée, la question d'enregistrer se
  pose comme pour toute capture modifiée.

## Conséquences

- **Ce que ça coûte.** Chaque geste de la vignette et de l'éditeur doit dire ce qu'il fait
  d'une capture qui n'a pas de fichier : le glisser-déposer et l'épingle n'en ont pas, rouvrir
  non plus. L'image vit en mémoire tant qu'une vignette ou l'éditeur la tient. Sous macOS, la
  vignette pose une zone de suivi (`plateforme::suivre_le_pointeur_sans_le_clavier`) pour
  voir le survol sans le clavier. Une 0.11.0 refuse la configuration entière dès que le délai
  y est écrit, comme pour tout champ d'une version plus récente.
- **Ce que ça ferme.** Une capture pour le presse-papiers qu'on n'a pas enregistrée n'existe
  plus que dans le presse-papiers. La copie suivante l'efface, et ni la bibliothèque, ni
  « rouvrir », ni la ligne de commande ne la retrouvent. Ctrl est prise pendant la sélection :
  un autre geste ne pourra plus y tenir Ctrl.
- **Ce qui la remettrait en cause.** Un système dont le presse-papiers perd l'image quand
  la vignette se ferme ou que l'application s'arrête : la capture se perdrait alors sans un
  mot, et le dossier temporaire écarté plus haut reviendrait en question. Ou bien une demande
  de choisir ce comportement par préréglage plutôt qu'au geste : l'action écartée viendrait
  alors s'ajouter au geste, sans le remplacer.

## Suites

- Essayer sur le Mac et sur Windows (`essai/A-ESSAYER.md`) :
  - le survol de la vignette sans le clavier, sous macOS ;
  - l'application qui reprend le clavier après la sélection, sous Windows ;
  - l'image encore collable après la fermeture de la vignette et après celle de l'application.
- La spécification (§ 3, § 4.1, § 6) et le format de la configuration
  (`docs/format-configuration.md`) le disent dans le même changement.
