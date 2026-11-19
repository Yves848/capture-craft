# Version testable de Capture-Craft

- **Construite depuis :** {{VERSION}}
- **Le :** {{DATE}}

Une version à essayer sur ta machine, pas une version à distribuer : les exécutables ne sont
pas signés pour être distribués.

## Ce que c'est

**Capture-Craft** — `Capture-Craft.app` sous macOS, `capture-craft.exe` sous Windows : il vit
en tâche de fond, son icône dans la barre des menus (macOS) ou la zone de notification
(Windows). Le raccourci — `⌘⇧4` sous macOS, `Impr. écran` sous Windows — fige les écrans ;
tu traces une zone ; la capture entre dans la bibliothèque, `Images/Capture-Craft`, et une
vignette paraît dans un coin. De la vignette : copier, glisser vers une autre application,
annoter dans l'éditeur, fermer. On le quitte depuis le menu de son icône.

**`ccraft`**, la ligne de commande, sans fenêtre : elle rend un document annoté en image. Elle
sert ici à vérifier que ta machine dessine exactement la même image que celle qui a construit
la version.

| Fichier | Ce que c'est |
|---|---|
| `Capture-Craft.app` | Capture-Craft pour macOS 14 ou plus récent, processeur Apple — seulement dans la version déposée sur le Mac, voir plus bas |
| `windows/capture-craft.exe` | Capture-Craft pour Windows 11, processeur Intel ou AMD |
| `linux/capture-craft` | Pour Linux : tout sauf la capture, remplacée par deux écrans inventés |
| `macos/ccraft`, `windows/ccraft.exe`, `linux/ccraft` | La ligne de commande |
| `essai/capture.png`, `essai/capture.json` | Une capture factice — rien de réel — et son document annoté |
| `attendu/aplatie.png` | L'image que donne ce document sur la machine qui a construit la version |
| `SHA256SUMS` | Les empreintes des exécutables |

Capture-Craft pour macOS ne se construit pas sur la machine de développement : il lie les
bibliothèques d'Apple, qui ne s'emploient que sur un Mac. Il se construit donc sur le Mac, et
y est déposé, dans Téléchargements, avec le reste de cette version.

## Nouveau dans cette version

**La chaîne** (issue #8) : le raccourci, la sélection sur les écrans figés, la bibliothèque,
la vignette, et l'éditeur ouvert depuis elle. **Tout ce qui touche au système — capture,
raccourci, icône, glisser — n'a jamais tourné ailleurs que chez toi** : sous Linux, il se
compile et se contrôle, et le parcours entier tourne avec une capture factice. Attends-toi à
ce qu'un essai échoue ; un échec doit se dire, à l'écran ou dans la fenêtre d'accueil.

La bibliothèque : une image par capture, déjà aplatie, au nom daté —
`2026-11/2026-11-19 14.02.11 Safari.png`. L'original et ses annotations sont à part, dans
`.originaux`, un dossier caché ([ADR 0011](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)).

## Préparer, une fois

**macOS** — rien à débloquer si la version a été déposée sur le Mac. Deux réglages :

- **le raccourci** : `⌘⇧4` appartient au système. Dans *Réglages Système › Clavier ›
  Raccourcis clavier… › Captures d'écran*, décoche « Enregistrer une image de la zone
  sélectionnée dans un fichier ». La fenêtre d'accueil de Capture-Craft dit si c'est fait ;
  `Réessayer` relit le réglage ;
- **l'enregistrement de l'écran** : à la première capture, macOS le demande. Accorde-le dans
  *Réglages Système › Confidentialité et sécurité › Enregistrement de l'écran et de l'audio
  du système*, puis quitte Capture-Craft et relance-le.

**Windows**, dans PowerShell, depuis le dossier décompressé :

```powershell
Unblock-File windows\capture-craft.exe, windows\ccraft.exe
```

Puis **le raccourci** : Windows 11 garde `Impr. écran` pour son outil Capture. Dans
*Paramètres › Accessibilité › Clavier*, désactive « Utiliser la touche Impr. écran pour
ouvrir la capture d'écran », puis `Réessayer` dans la fenêtre d'accueil.

## Essayer la chaîne

Lance Capture-Craft : double-clic sur `Capture-Craft.app`, ou sur `windows\capture-craft.exe`.
La fenêtre d'accueil s'ouvre : l'état du raccourci, le dossier de la bibliothèque, ce qui a
échoué. Ferme-la : Capture-Craft reste, son icône dans la barre des menus ou la zone de
notification.

1. **Le raccourci.** `⌘⇧4`, ou `Impr. écran`. Chaque écran se fige-t-il, entièrement —
   barre des menus et Dock compris, barre des tâches comprise ? L'image figée est-elle
   **nette**, indiscernable de l'écran d'avant ? Une bordure jaune paraît-elle sous Windows ?
   `Échap` doit tout annuler, sans rien ranger.
2. **Une zone.** Trace-la. La loupe montre-t-elle des pixels francs ? Les dimensions annoncées
   pendant le tracé sont-elles celles de l'image rangée ?
3. **Deux écrans de densités différentes** — l'écran du Mac et un écran externe, par exemple.
   Une zone s'arrête au bord de l'écran où elle commence : c'est voulu, une image composée
   des deux serait floue d'un côté. Commence une zone sur chacun des deux : chaque image
   rangée est-elle nette, et découpée exactement où tu as tracé ?
4. **La vignette**, dans le coin de l'écran de la capture. `Copier`, puis colle dans Teams,
   Mail, une issue GitLab. Puis **glisse** l'image de la vignette — ou le bouton à côté de
   `Copier` — vers les trois mêmes. L'image arrive-t-elle, et est-ce bien l'image, pas un
   lien ni un fichier vide ?
5. **Annoter.** Le crayon de la vignette ouvre l'éditeur sur la capture. Une flèche, un
   masque, puis enregistre (`⌘S`, `Ctrl+S`). La vignette montre-t-elle l'image annotée ?
6. **La bibliothèque.** *Ouvrir la bibliothèque*, depuis le menu de l'icône ou l'accueil : le
   Finder ou l'Explorateur montre-t-il le dossier du mois, l'image **aplatie** — masque
   compris —, et **pas** le dossier `.originaux` ? Le nom porte-t-il la bonne application ?
7. **Quitter**, depuis le menu de l'icône, l'éditeur ouvert avec une annotation non
   enregistrée : Capture-Craft doit demander d'enregistrer, et `Annuler` doit le garder ouvert.
8. *macOS* — **la version suivante** : quand une nouvelle version sera déposée, la première
   capture doit marcher sans redonner l'autorisation d'enregistrer l'écran
   ([ADR 0012](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0012-les-versions-de-developpement-pour-macos-se-signent-d-une-id.md)).
   Dans celle-ci, note seulement si l'autorisation a été demandée une fois, et une seule.

L'éditeur s'ouvre aussi seul, depuis le menu de l'icône : tout ce qu'il faisait avant — les
outils et leurs lettres, le texte au clavier AZERTY, les accents par touches mortes,
`Copier`, l'export — est toujours là, et toujours à essayer.

Et dis ce qui gêne : ce qui manque, ce qui est lent, ce qui surprend.

## Vérifier le rendu

```sh
macos/ccraft rendre essai/capture.json --sortie aplatie.png          # macOS
windows\ccraft.exe rendre essai\capture.json --sortie aplatie.png    # Windows
```

Le JSON affiché doit avoir pour `sha256` :

```
{{EMPREINTE}}
```

Si c'est le cas, ta machine dessine exactement les mêmes pixels que celle qui a construit la
version. Sinon, rends le JSON.

## Ce qu'il faut rendre

Dans l'issue que cite la demande de fusion, pour chaque machine : tes réponses aux huit points,
ce qui gêne, le `sha256`, et tout message d'erreur — ceux de la fenêtre d'accueil compris.
