# Synthèse — CleanShot X et Snagit, face à face

- **Date :** 2026-11-18 (issue #1)
- **S'appuie sur :** l'[analyse de CleanShot X](cleanshot-x.md) et l'[analyse de Snagit](snagit.md),
  qui portent les sources et ce qui n'a pas été vérifié.
- **Mène à :** la [proposition](../proposition.md), et au brainstorming dont les questions
  sont posées [en fin de document](#questions-pour-le-brainstorming).
- **Le brainstorming a eu lieu le 2026-11-18 :** ses [réponses](#réponses-du-brainstorming)
  sont à la suite des questions, et la [spécification](../specification.md) en découle.

## Deux outils, deux idées de ce qu'est une capture

Les deux outils ont à peu près la même liste de fonctions sur le papier. Ils ne se
ressemblent pas à l'usage, parce qu'ils ne répondent pas à la même question.

| | CleanShot X | Snagit |
|---|---|---|
| **La capture est…** | une image qu'on **passe** à quelqu'un ou à une application | la matière d'un **document** qu'on fabrique |
| **Après la capture** | une vignette, et on décide | un éditeur, et on travaille |
| **Vertu première** | la vitesse du chemin court | la profondeur du chemin long |
| **Ce qui se conserve** | un mois d'historique | tout, classé et cherchable |
| **Cohérence visuelle** | de bons défauts | des styles, des thèmes, des gabarits |
| **Modèle** | achat, un Mac | abonnement, activation tous les 90 jours |

Aucun des deux n'a tort. Mais chacun paie sa vertu par un défaut symétrique : CleanShot X
est rapide et **oublie** ; Snagit se souvient de tout et **ralentit** chaque capture d'un
passage par l'éditeur.

**Le croisement avantageux n'est pas l'union des deux listes.** C'est le chemin court de
l'un, posé sur la mémoire et la cohérence de l'autre — et rien de ce qui alourdit le second.

## Fonction par fonction

« Meilleur » désigne l'outil dont la réalisation est la plus aboutie d'après les analyses ;
ce n'est pas une mesure. « Non » veut dire *absent de la documentation lue* : tu utilises les
deux outils, moi aucun, et une ligne fausse ici se corrige d'un mot. La dernière colonne est
ma recommandation, à discuter.

| Domaine | CleanShot X | Snagit | Meilleur | Pour Capture-Craft |
|---|---|---|---|---|
| Zone, fenêtre, plein écran | oui | oui, avec aimantation aux éléments d'interface | égalité | socle |
| Aides à la sélection | réticule, loupe, **gel de l'écran** | dimensions exactes, rapport verrouillé | CleanShot X | les deux listes : elles ne se recouvrent pas |
| Tout-en-un | oui | oui, avec choix image / vidéo après le tracé | égalité | socle |
| **Préréglages de capture** | non | **oui, un raccourci chacun** | Snagit | à reprendre — voir [question 2](#questions-pour-le-brainstorming) |
| Capture de menus et d'infobulles | par le gel de l'écran | mode dédié, cascades comprises | égalité | le gel de l'écran suffit et sert ailleurs |
| Capture défilante | manuelle ou automatique, deux sens | manuelle ou automatique, deux sens | Snagit, d'après un utilisateur des deux | manuelle d'abord — voir [question 6](#questions-pour-le-brainstorming) |
| **Vignette d'après-capture** | **oui, glisser-déposer compris** | non | CleanShot X | à reprendre : le centre de l'outil |
| **Image épinglée** | **oui, traversable par les clics** | non | CleanShot X | à reprendre |
| Reconnaissance de texte | **mode de capture direct** | à la capture, et **édition du texte dans l'image** | CleanShot X pour le geste | le geste de CleanShot X |
| Flèches, formes, texte | sobre, 4 styles de flèche | très complet | selon l'usage | la sobriété — voir [question 4](#questions-pour-le-brainstorming) |
| Compteur d'étapes | oui | oui, et **bulles** | Snagit | les deux |
| Flou et pixellisation | **irréversibles par construction** | flou | CleanShot X | à reprendre tel quel |
| **Expurgation assistée** | non | **oui, par détection** | Snagit | à reprendre — voir [question 5](#questions-pour-le-brainstorming) |
| Projecteur | oui | sous macOS seulement | CleanShot X | à reprendre |
| **Styles enregistrés, thèmes** | couleurs favorites | **oui** | Snagit | à reprendre |
| Gabarits de mise en page | non | oui | Snagit | plus tard |
| Habillage (fond, marges) | **oui, préréglé** | non | CleanShot X | plus tard, ou jamais — voir [question 4](#questions-pour-le-brainstorming) |
| Découpe de bande | non | **oui** | Snagit | à reprendre |
| Déplacer les éléments d'une capture | non | **oui** | Snagit | plus tard — voir [question 4](#questions-pour-le-brainstorming) |
| Simplification | non | **oui** | Snagit | plus tard — voir [question 4](#questions-pour-le-brainstorming) |
| **Bibliothèque** | historique d'un mois | **permanente, provenance automatique, étiquettes** | Snagit | à reprendre — voir [question 3](#questions-pour-le-brainstorming) |
| Format éditable | `.cleanshot` | `.snagx`, non documenté, perd entre plateformes | aucun | un format documenté — voir [question 8](#questions-pour-le-brainstorming) |
| Vidéo et GIF | **enregistrement soigné, montage Studio** | enregistrement, montage minimal | CleanShot X | hors de la première version — voir [question 7](#questions-pour-le-brainstorming) |
| Mode opératoire automatique | non | **Step Capture** | Snagit | plus tard |
| Partage | nuage de l'éditeur | **destinations nombreuses**, fermées | Snagit | des destinations ouvertes — voir [question 9](#questions-pour-le-brainstorming) |
| Automatisation | schéma d'URL, **sans retour** | préréglages, traitement par lot | aucun | à refaire — voir plus bas |
| Deux plateformes | non | oui, inégales | — | la raison d'être du projet |

## Ce que ni l'un ni l'autre ne fait

C'est ici que l'outil commun peut valoir mieux que la somme des deux.

1. **Être le même outil partout.** Mêmes fonctions, mêmes raccourcis à la disposition près,
   même format, mêmes réglages portés d'une machine à l'autre. Snagit prouve que « exister
   sur deux plateformes » n'y suffit pas.
2. **Une automatisation qui rend un résultat.** Une ligne de commande qui capture, écrit le
   chemin du fichier sur sa sortie et rend un code de retour : un script, Hammerspoon ou un
   agent peut alors enchaîner. Le schéma d'URL de CleanShot X lance et n'apprend rien.
3. **Des destinations qui t'appartiennent.** Un dossier de projet, un coffre Obsidian, une
   issue GitLab, une commande au choix — plutôt que le nuage d'un éditeur ou une liste
   d'intégrations fermée.
4. **Un format éditable documenté**, lisible par un script, stable entre plateformes.
5. **Des raccourcis qui ne supposent pas QWERTY.** Snagit l'avoue dans sa documentation ;
   aucun des deux n'est pensé pour AZERTY.
6. **Pas de compte, pas d'activation, pas de dépendance qui expire.** Snagit a perdu trois
   fonctions le 1ᵉʳ mai 2026 parce qu'une licence tierce arrivait à échéance.
7. **Une sortie en texte.** Coller une capture dans un document Markdown — image rangée au bon
   endroit, lien inséré — est le geste quotidien d'un analyste qui écrit, et aucun des deux
   ne le fait.

## Ce que je recommande de prendre à chacun

**De CleanShot X — le chemin court :**
la vignette d'après-capture avec glisser-déposer, l'image épinglée traversable, la
reconnaissance de texte en mode de capture, le gel de l'écran avec réticule et loupe, le flou
irréversible, la sobriété de l'éditeur.

**De Snagit — la mémoire et la cohérence :**
les préréglages de capture à raccourci, les styles enregistrés et les thèmes, l'outil Étape et
les bulles, la découpe de bande, l'expurgation assistée, la bibliothèque à provenance
automatique.

**À ne prendre ni à l'un ni à l'autre :**
le nuage propriétaire, l'abonnement et l'activation, l'éditeur comme passage obligé, le
montage vidéo, les intégrations fermées, la course aux fonctions dites « IA ».

## Questions pour le brainstorming

Chacune est une décision qui t'appartient. Je donne ma recommandation et ce qui la fonde ;
la [proposition](../proposition.md) est écrite en supposant ces recommandations retenues, et
se corrige si tu tranches autrement.

1. **À quoi servent tes captures, dans l'ordre ?** Preuve dans un ticket, mode opératoire,
   document d'analyse ou d'architecture, référence gardée sous les yeux, texte récupéré d'un
   écran. *Je ne le sais pas : je l'ai supposé d'après ton métier.* L'ordre réel décide de
   presque tout le reste, et c'est la première chose à corriger dans ce document.

2. **La vignette ou l'éditeur au centre ?**
   *Recommandation : la vignette, toujours ; l'éditeur à la demande.* Un préréglage peut
   demander l'ouverture directe de l'éditeur pour les usages qui le veulent. C'est le seul
   moyen d'avoir la vitesse de CleanShot X sans renoncer à la profondeur de Snagit : l'inverse
   — l'éditeur d'office, comme Snagit — fait payer le chemin long à chaque capture.

3. **Un historique qui s'efface, ou une bibliothèque qui dure ?**
   *Recommandation : une bibliothèque permanente, locale, faite de fichiers ordinaires dans un
   dossier.* Provenance relevée d'office (application, titre de fenêtre, date), recherche sur
   le texte reconnu dans l'image. Elle doit rester lisible sans l'outil : un dossier de PNG
   qu'un script parcourt, pas une base opaque.

4. **Jusqu'où l'éditeur va-t-il ?** Trois paliers, de coût et de risque croissants :
   - *annoter* — flèches, formes, texte, bulles, étapes, surligneur, flou, projecteur, rognage,
     découpe de bande, styles et thèmes ;
   - *habiller* — fond, marges, ombre, gabarits ;
   - *transformer* — déplacer des éléments, éditer le texte de l'image, simplifier.

   *Recommandation : le premier palier en entier, et rien des deux autres pour commencer.* Le
   troisième repose sur de l'analyse d'image dont la qualité se juge mal avant de l'avoir
   construite ; mieux vaut le décider une fois le reste en main. Le deuxième dépend de la
   réponse à la question 1 : il sert à présenter, pas à documenter.

5. **L'expurgation assistée, dès le début ?**
   *Recommandation : oui, dans sa forme simple.* Une fois la reconnaissance de texte en
   place, détecter adresses IP, courriels, jetons et numéros par motifs est peu de chose, et
   c'est la fonction qui évite l'accident — une capture partie avec un secret dedans. Les
   visages attendront.

6. **La capture défilante : manuelle ou automatique ?**
   *Recommandation : manuelle d'abord.* Tu fais défiler, l'outil assemble : c'est du
   traitement d'image, identique sur toutes les plateformes. L'automatique demande de piloter
   le défilement d'une autre application — des autorisations d'accessibilité, et un
   comportement propre à chaque système.

7. **La vidéo dans la première version ?**
   *Recommandation : non.* C'est un second produit dans le premier — encodage, son,
   synchronisation, montage — et les deux systèmes savent déjà enregistrer l'écran. Un
   enregistrement court en GIF ou MP4, sans montage, peut venir ensuite ; le mode Studio de
   CleanShot X n'est pas à reproduire.

8. **Un format éditable propre à l'outil ?**
   *Recommandation : oui, documenté, et jamais confondu avec ce qui se partage.* Un fichier
   ré-éditable garde l'image d'origine sous les annotations — **donc sous les flous**. Le
   partager, c'est partager ce qu'on a masqué, sans que rien ne le signale. Le format éditable
   reste dans la bibliothèque ; tout ce qui sort est aplati.

9. **Où partent les captures ?**
   *Recommandation : aucun service propre.* Presse-papiers, glisser-déposer, dossier, et des
   destinations décrites par l'utilisateur — une commande à lancer, un coffre Obsidian, une
   issue GitLab. À toi de dire lesquelles comptent vraiment.

10. **Linux, « après » — jusqu'où après ?**
    *Recommandation : l'éditeur, la bibliothèque et tout le traitement d'image tournent sous
    Linux dès le début ; seule la capture y attend.* Raison pratique : la machine sur laquelle
    je développe est sous Linux. Tout ce qui ne tourne pas ici, je ne peux pas le voir
    fonctionner — je l'écris, et c'est toi qui constates. Plus la part vérifiable ici est
    grande, moins le projet repose sur des essais à la main sur tes deux autres machines.

11. **Les raccourcis par défaut.**
    *Recommandation : des lettres, aucune touche de la rangée des chiffres, aucun symbole
    décalé — et jamais Ctrl+Alt sous Windows*, qui est AltGr sur un clavier français et sert
    à taper `€`, `@`, `#`, `{`. Le détail est dans la proposition. À confronter à tes
    raccourcis Hammerspoon existants : leur configuration n'est pas sur le P720, je ne l'ai
    pas lue.

## Réponses du brainstorming

Données par Yves le 2026-11-18. Les questions ci-dessus sont laissées telles qu'elles ont été
posées ; la [spécification](../specification.md) porte ce qui en découle.

| # | Question | Réponse |
|---|---|---|
| 1 | À quoi servent les captures ? | Aux quatre usages, toutes les semaines, sans ordre entre eux : preuve dans un ticket, mode opératoire, document d'analyse, référence sous les yeux |
| 2 | La vignette ou l'éditeur au centre ? | La vignette ; l'éditeur sur demande |
| 3 | Historique ou bibliothèque ? | Bibliothèque permanente, en fichiers ordinaires |
| 4 | Jusqu'où va l'éditeur ? | Annoter seulement, pour la première version |
| 5 | Le masquage assisté, dès le début ? | Oui, par motifs |
| 6 | La capture défilante ? | Manuelle, après la première version |
| 7 | La vidéo ? | Plus tard, et courte : GIF ou MP4 sans montage |
| 8 | Un format éditable ? | Non posée en séance : la recommandation est tenue pour acquise — une capture annotée se rouvre, et tout ce qui sort est aplati. À confirmer |
| 9 | Où partent les captures ? | Document Markdown, issue GitLab ou GitHub, commande au choix — en plus du presse-papiers, du glisser-déposer et d'un dossier |
| 10 | Linux, jusqu'où après ? | Tout sauf la capture, dès le début |
| 11 | Les raccourcis par défaut ? | Ceux du système, déjà dans les doigts : ⌘⇧4 sous macOS, Impr. écran sous Windows |
| — | Sur quoi tourne Windows ? | Windows 11, sur un PC Intel ou AMD |
| — | Distribution et licence ? | Logiciel libre, sous `MIT OR Apache-2.0` — [ADR 0003](../adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md) |

Toutes les réponses suivent la recommandation. **Ce que la séance n'a pas tranché :** le
moment où viennent les destinations de la question 9 — la spécification les range après la
première version, c'est ma lecture — ; et l'architecture, qui attend un prototype.
