# Prototype jetable — issue #2

**Rien ici n'est destiné à durer.** Ce dossier sera supprimé quand
l'[ADR 0002](../docs/adr/0002-architecture.md) aura été décidé. Il n'est pas le début de
l'outil : il existe pour éprouver, sur tes deux machines, ce que la
[proposition](../docs/proposition.md#les-choix-structurants-et-ma-recommandation) recommande
sans l'avoir essayé.

## Les quatre questions

1. La sélection sur des écrans figés tient-elle sur deux écrans de densités différentes —
   image nette, zone découpée au bon endroit ?
2. La capture par ScreenCaptureKit (macOS) et par Windows Graphics Capture (Windows 11)
   fonctionne-t-elle depuis Rust, et en combien de temps ?
3. Le glisser-déposer d'une vignette vers une autre application fonctionne-t-il sous egui ?
4. La saisie des accents par touches mortes fonctionne-t-elle dans un champ de texte egui,
   sur un clavier AZERTY ?

## Ce qui est déjà su, et ce qui ne l'est pas

Le prototype a été écrit sous Linux, où ni l'une ni l'autre capture n'existe.

| | État |
|---|---|
| Le code se contrôle en types pour Linux, Windows et macOS | **vérifié** — `cargo check`, code 0 pour les trois cibles |
| La géométrie — sélection vers pixels, découpe, lecture du tampon d'image | **vérifié** — 16 tests, chacun vu au rouge sur une mutation du code |
| Une session de capture refusée rend sa raison, pas un faux délai ; le journal des bibliothèques est retenu sans doublon | **vérifié** — 6 tests, chacun vu au rouge sur une mutation du code |
| Le parcours entier sous Linux, avec deux écrans inventés | **vérifié** sur un affichage virtuel : zone tracée de (100, 100) à (300, 250) points sur l'écran de densité 2, fichier de 400 × 300 pixels découpé en (200, 200), mire retrouvée au pixel près |
| Les accents par touches mortes sous Linux (X11) | **vérifié** — `^` puis `e` donne `ê`, un seul point de code U+00EA |
| Le rapport reçoit les avertissements des bibliothèques, et il est réécrit à la sortie, fenêtre fermée par le système comprise | **vérifié** sur un affichage virtuel, avec contre-épreuve sur la version d'avant |
| Le réglage de la densité du processus sous Windows, avant la capture | **jamais exécuté** — le rapport dit s'il a été accepté |
| La capture sous macOS et sous Windows | **jamais exécutée** |
| Les fenêtres de sélection au-dessus de la barre de menus, du Dock, de la barre des tâches | **jamais exécuté** |
| Le glisser-déposer | **jamais exécuté** — non réalisé sous Linux |
| La sensation : délai, netteté, fluidité | **ne peut se juger que par toi** |

Autrement dit : tout ce qui touche au système est du code qui compile et n'a jamais tourné.
Attends-toi à ce qu'un essai échoue ; le rapport est fait pour dire où.

Ce code a été relu contre les sources des bibliothèques qu'il appelle, faute de pouvoir
l'exécuter. Trois défauts en sont sortis, corrigés avant les essais — ils auraient faussé le
verdict plutôt que de le bloquer :

- **Windows, netteté.** La capture crée une file de messages avant que la boîte à outils ne
  déclare le processus conscient de la densité des écrans ; le système peut alors refuser ce
  réglage, sans bruit, et étirer les fenêtres. L'image figée aurait été floue pour une raison
  étrangère à l'architecture. Le prototype le déclare maintenant en premier ; le champ
  `densite_du_processus` du rapport dit si le système l'a accepté.
- **Windows, capture refusée.** Un refus immédiat du système était rapporté comme « aucune
  image reçue en 10 secondes », et sa vraie raison perdue.
- **Partout, journal des bibliothèques.** Un écran introuvable, une fenêtre non créée, un
  refus de la carte graphique ne donnent pas d'erreur : la boîte à outils écrit une ligne de
  journal que personne ne lisait. Elles s'affichent maintenant dans le terminal et entrent
  dans le champ `avertissements` du rapport.

Cette relecture ne remplace pas un essai : elle n'a rien trouvé à redire au code macOS, ce
qui ne dit pas qu'il marche.

## Préparer la machine

**macOS** — les outils de ligne de commande d'Xcode, pour l'édition de liens, et Rust :

```sh
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Windows 11** — [rustup](https://rustup.rs), qui propose d'installer les *Build Tools* de
Visual Studio ; accepter, avec la charge « Développement Desktop en C++ ».

La première compilation prend plusieurs minutes sur chaque machine.

## Lancer

Depuis ce dossier, dans l'ordre :

```sh
cargo run --release -- diag
```

Capture seule, sans fenêtre. Écrit une image par écran et `rapport.json` dans
`ccraft-proto-sortie/`, et affiche le rapport. **Commencer par là** : si la capture ne marche
pas, le reste n'a pas de sens.

```sh
cargo run --release
```

Le parcours entier : les écrans se figent, tu traces une zone — ou `E` pour l'écran entier,
`Échap` pour annuler —, puis une fenêtre « vignette » montre la découpe.

### Sous macOS, la première fois

Le système demande l'autorisation d'enregistrer l'écran. Elle se donne **à l'application qui
lance le prototype — ton terminal**, dans *Réglages Système › Confidentialité et sécurité ›
Enregistrement de l'écran*. Il faut ensuite quitter et relancer le terminal. Le prototype
refuse de capturer tant qu'elle manque, et le dit.

C'est une limite du prototype : il n'éprouve pas le chemin d'une vraie application, qui
demande l'autorisation en son nom.

## Ce qu'il faut regarder

Pour chacun, la réponse et, si c'est non, ce que tu vois à la place.

**Pendant la sélection**

1. Chaque écran est-il entièrement couvert par son image figée — barre de menus et Dock
   compris sous macOS, barre des tâches comprise sous Windows ?
2. L'image figée est-elle **nette**, indiscernable de l'écran d'avant ? La loupe montre-t-elle
   des pixels francs ?
3. L'apparition est-elle immédiate, ou y a-t-il une animation, un changement de bureau, un
   temps mort ?
4. Si tu as deux écrans de densités différentes : les trois réponses valent-elles pour les
   deux ?
5. *Windows* — une bordure jaune est-elle apparue autour de l'écran au moment de la capture ?

**Dans la vignette**

6. L'image découpée est-elle exactement la zone tracée ? Les dimensions annoncées pendant le
   tracé sont-elles celles de `ccraft-proto-sortie/selection.png` ?
7. **Glisser** l'image de la vignette vers : le Finder ou l'Explorateur ; un champ de message
   — Teams, Mail — ; une issue GitLab dans le navigateur. L'image arrive-t-elle ?
8. **Copier**, puis coller dans une autre application. L'image arrive-t-elle ?
9. **Accents** — taper `é è ê ë à ç ù ô î ï ñ` dans le champ. Le texte est-il juste ? Les
   points de code affichés dessous doivent en donner un seul par lettre accentuée : `ê` est
   `U+00EA`.

**Sous macOS, un essai de plus**

```sh
cargo run --release -- --mode moniteur
```

Par défaut, chaque fenêtre de sélection est une fenêtre sans bordure, placée d'après la
géométrie de l'écran et passée au-dessus de la barre de menus. `--mode moniteur` utilise à la
place le plein écran de la boîte à outils. Dire lequel des deux se comporte le mieux répond
à une question ouverte de l'architecture.

## Ce qu'il faut me rendre

Dans l'issue #2, pour chaque machine :

- le contenu de `ccraft-proto-sortie/rapport.json`, après le parcours entier — il est
  réécrit une dernière fois à la sortie, même si tu fermes la fenêtre sans passer par
  « Terminer » ;
- les neuf réponses ci-dessus ;
- tout message d'erreur affiché dans le terminal.

L'issue reçoit les commentaires même fermée.

Dans le rapport, à lire d'abord : `erreurs`, `avertissements`, et pour chaque écran de `vues`
le champ `un_pixel_pour_un` — faux, l'image figée n'est pas affichée à sa taille réelle.
Sous Windows, `densite_du_processus` doit dire « acceptée ».

## Options

| Option | Effet |
|---|---|
| `diag` | capture seule, sans fenêtre |
| `--mode fenetre` ou `moniteur` | comment poser les fenêtres de sélection ; `fenetre` par défaut sous macOS, `moniteur` sous Windows, où la géométrie des écrans n'est pas lue |
| `--factice` | deux écrans inventés au lieu d'une vraie capture — pour essayer l'interface seule |
| `--sortie DOSSIER` | où écrire images et rapport |

## Ce que le prototype ne fait pas, exprès

Pas de raccourci global — lancer le programme, c'est capturer. Une seule capture par
lancement. Pas de capture de fenêtre, pas d'annotation, pas de bibliothèque, pas de texte
reconnu. La vignette est une fenêtre ordinaire, pas la vignette de la spécification.
