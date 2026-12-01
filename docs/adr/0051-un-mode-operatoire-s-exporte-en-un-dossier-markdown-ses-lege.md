# ADR 0051 — Un mode opératoire s'exporte en un dossier Markdown, ses légendes en texte, sans PDF ni DOCX

- **Date** : 2026-12-01
- **Statut** : accepté
- **Portée** : ce que produit l'export d'un mode opératoire, par l'application comme par
  `ccraft mode-operatoire` — le texte et le nom des images, écrits par
  `coeur/src/mode_operatoire.rs` ; le dossier, écrit par `app/src/mode_operatoire.rs` et
  `cli/src/main.rs`. Issue #67.

## Contexte

Le mode opératoire est l'un des quatre usages hebdomadaires de l'outil (spécification, § 1) :
une suite de captures numérotées et commentées. Jusqu'ici, rien ne le sortait : la
bibliothèque ne savait choisir qu'une capture à la fois (A-19), et le skill des agents
faisait écrire le Markdown à la main, image par image
(`skills/capture-craft/references/mode-operatoire.md`). L'analyse de la notice le place en
troisième recommandation (`docs/analyse/notice.md`, *Ce que je recommande ensuite*) ; la
spécification range déjà une destination Markdown au § 4.2.

L'issue #67 laisse une question ouverte : PDF et DOCX, ou non. Snagit exporte son *Step
Capture* vers Word, PowerPoint et Keynote, et vers Markdown sous macOS seulement
(`docs/analyse/snagit.md`, ligne 58). Deux autres questions se posent dès qu'on écrit le
texte : ce qu'est une légende — du Markdown qu'on recopie, ou du texte —, et ce que devient le
mode opératoire une fois exporté.

Deux contraintes ne se discutent pas. Ce qui sort de l'outil est aplati (§ 5.2) : une étape
ne peut pas être l'image d'origine d'un document, que ses masques ne couvrent pas. Un échec se
voit (§ 5.5) : un export ne peut pas rendre un mode opératoire plausible et faux.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Un dossier : `README.md` et, à côté, `01.png`, `02.png`… | Se lit tel quel dans GitLab, GitHub, un wiki, un éditeur ; chaque image se reprend seule ; aucune dépendance | Plusieurs fichiers à joindre à un courriel ; pas de mise en page | **retenue** |
| Un PDF | Un seul fichier, qui s'imprime et se joint | Mettre en page : couper le texte, paginer, embarquer une police et sa licence ; une bibliothèque de plus, pour un fichier qu'on ne retouche plus | écartée pour l'instant |
| Un DOCX | Ce que Snagit propose d'abord ; ce qu'on ouvre au bureau, et qu'on y retouche | Écrire du Office Open XML — styles, images, numérotation — pour un usage qu'aucune issue ne demande encore | écartée pour l'instant |
| La légende recopiée en Markdown | Gras, liens, code dans la légende | Des pertes sans un mot : `<nom>` disparaît comme une balise, `1.` devient une liste, une clôture de code ouverte avale les étapes suivantes, un `#` en tête fait un titre | écartée |
| Le mode opératoire gardé dans un fichier de l'outil, pour le rouvrir | Ré-exporter après avoir retouché une capture, reprendre une légende | Un format de plus, à versionner et à figer comme le document (ADR 0005), et sa place dans la bibliothèque | écartée pour l'instant |

Le dossier plat suit le mot de l'issue — les images « à côté ». Un sous-dossier `images/`
aurait éloigné le texte de ce qu'il montre sans rien ajouter.

## Décision

Un mode opératoire s'exporte en un dossier neuf : `README.md` donne le titre puis, pour
chaque étape dans l'ordre, « Étape N », sa légende et son image, et chaque image est posée à
côté, aplatie, `01.png`, `02.png`… ; une légende est du texte, échappé pour paraître telle
qu'on l'a tapée, ses sauts de ligne compris ; il n'y a ni PDF ni DOCX.

Deux règles en découlent :

- **Rien n'est remplacé, rien n'est à moitié écrit.** Toutes les images se rendent avant
  d'écrire quoi que ce soit ; le dossier s'écrit sous un nom provisoire et ne prend le sien
  qu'une fois complet. `ccraft` refuse un dossier qui existe ; l'application prend le nom
  libre suivant, `Titre 2`, `Titre 3`…
- **Une étape est l'image que montre la bibliothèque**, rendue de son document avec le
  filigrane de l'enregistrement. `ccraft` refuse l'image d'origine d'un document posé à
  côté d'elle.

## Conséquences

- **Ce que ça coûte** : une légende ne porte ni gras, ni lien, ni code ; qui en veut retouche
  `README.md` après l'export. Le texte brut de `README.md` est moins lisible que son rendu —
  `1\. Ouvre \<réglages\>`. Qui doit remettre un PDF ou un document Word convertit lui-même,
  par un outil tiers ; aucune conversion n'a été essayée ici. Le mot « Étape » est celui de
  la langue de l'application ; `ccraft`, en français seulement, écrit toujours « Étape ».
- **Ce que ça ferme** : peu de chose. L'outil ne relit jamais ce qu'il exporte : changer de
  format ne coûte que l'écrivain. Mais un agent ou un script qui s'appuie sur `README.md` et
  `NN.png` casserait ; `ccraft` rend les noms écrits dans sa description JSON, c'est elle
  qu'il faut lire. Le mode opératoire n'existe nulle part ailleurs que dans ce dossier : le
  dialogue fermé, ses légendes ne se retrouvent que dans `README.md`.
- **Ce qui la remettrait en cause** : des modes opératoires remis surtout à des lecteurs de
  Word, ou le besoin de ré-exporter après retouche. Le cœur sépare déjà le plan — le texte et
  les noms d'images, `ModeOperatoire` — de l'écriture : un export DOCX ou PDF le lirait sans
  toucher au reste.

## Suites

- La spécification passe le PDF et le DOCX d'un mode opératoire au § 4.3, *non décidé*.
- A-48 suit l'essai d'Yves ; A-19 perd « choisir plusieurs captures à la fois ».
