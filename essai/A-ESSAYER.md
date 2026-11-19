# Version testable de Capture-Craft

- **Construite depuis :** {{VERSION}}
- **Le :** {{DATE}}

Une version à essayer sur ta machine, pas une version à distribuer : les exécutables ne sont
pas signés.

## Ce que c'est

**L'éditeur** — `Capture-Craft.app` sous macOS, `capture-craft.exe` sous Windows : on y ouvre
une capture, on l'annote à la souris, on l'enregistre, on l'exporte ou on la copie pour la
coller ailleurs. La capture d'écran elle-même n'y est pas encore : prends-la avec l'outil du
système, puis ouvre-la ou colle-la dans l'éditeur.

**`ccraft`**, la ligne de commande, sans fenêtre : elle rend un document annoté en image. Elle
sert ici à vérifier que ta machine dessine exactement la même image que celle qui a construit
la version.

| Fichier | Ce que c'est |
|---|---|
| `Capture-Craft.app` | L'éditeur pour macOS, processeur Apple — seulement dans la version déposée sur le Mac, voir plus bas |
| `windows/capture-craft.exe` | L'éditeur pour Windows 11, processeur Intel ou AMD |
| `linux/capture-craft` | L'éditeur pour Linux |
| `macos/ccraft`, `windows/ccraft.exe`, `linux/ccraft` | La ligne de commande |
| `essai/capture.png`, `essai/capture.json` | Une capture factice — rien de réel — et son document annoté |
| `attendu/aplatie.png` | L'image que donne ce document sur la machine qui a construit la version |
| `SHA256SUMS` | Les empreintes des exécutables |

L'éditeur pour macOS ne se construit pas sur la machine de développement : il lie les
bibliothèques d'Apple, qui ne s'emploient que sur un Mac. Il se construit donc sur le Mac, et
y est déposé, dans Téléchargements, avec le reste de cette version.

## Nouveau dans cette version

**L'allure de l'éditeur** (issue #7). Une seule barre d'icônes : à gauche le fichier et
l'historique, au centre les outils, à droite `Copier` et l'export. Dessous, une barre de
réglages qui suit l'outil — couleur, épaisseur, motif du masque. En bas, l'état : le
fichier, sa taille, le nombre d'annotations, le zoom. L'éditeur prend le thème clair ou
sombre du système. Les icônes sont dessinées pour Capture-Craft, et chacune fait, au survol,
le geste de son outil : la flèche s'allonge, le rectangle s'étire, le crayon écrit, le
masque se pixellise.

**L'éditeur.** Les outils : flèche, ligne, rectangle, ellipse, crayon, surligneur, texte,
masque — mosaïque ou aplat noir. Chaque outil a sa lettre, sans touche de modification :
`V` sélection, `F` flèche, `L` ligne, `R` rectangle, `E` ellipse, `C` crayon,
`S` surligneur, `T` texte, `M` masque. Survole un outil : sa bulle donne sa lettre.

## Préparer, une fois

**macOS** — rien, si la version a été déposée sur le Mac. Pour une version téléchargée
depuis GitLab, dans le Terminal, depuis le dossier décompressé :

```sh
xattr -dr com.apple.quarantine Capture-Craft.app macos/ccraft
chmod +x macos/ccraft
```

**Windows**, dans PowerShell, depuis le dossier décompressé :

```powershell
Unblock-File windows\capture-craft.exe, windows\ccraft.exe
```

## Essayer l'éditeur

Lance-le : double-clic sur `Capture-Craft.app`, ou sur `windows\capture-craft.exe`.

1. **Ouvrir.** `Ouvrir une image…`, au milieu de la fenêtre vide, puis `essai/capture.png` —
   ou glisse le fichier dans la fenêtre.
   Ouvre ensuite une vraie capture : prends-la avec l'outil du système, copie-la, et colle-la
   dans l'éditeur (`⌘V`, `Ctrl+V` sous Windows).
2. **Annoter.** Une flèche, un cadre autour d'une ligne, un masque sur une donnée sensible,
   un texte. Change la couleur et l'épaisseur — d'abord avant de dessiner, puis sur une
   annotation choisie avec la sélection.
3. **Le texte, au clavier AZERTY.** Outil texte, clic sur l'image, puis tape
   `é è ê ë à ç ù ô î ï « » €`. Les accents par touches mortes — `^` puis `e` — donnent-ils
   `ê` ? `Entrée` valide, `Maj+Entrée` passe à la ligne, `Échap` annule.
4. **Corriger.** Sélection (`V`) : clique une annotation, déplace-la, supprime-la (`⌫`).
   Annule (`⌘Z`), rétablis (`⌘⇧Z`). Double-clic sur un texte : il se modifie.
5. **Sortir l'image.** `Copier`, puis colle dans Teams, Mail, ou une issue GitLab. L'icône à
   droite de `Copier` exporte un PNG (`⌘E`). L'icône d'enregistrement, en haut à gauche
   (`⌘S`), écrit le document à côté de l'image : rouvrir l'image le reprend, annotations
   comprises.
6. **Ferme** avec des annotations non enregistrées : l'éditeur doit le demander.
7. **L'allure.** Passe le système en clair, puis en sombre : l'éditeur suit-il ? Survole
   les icônes une à une : le geste se lit-il, ou distrait-il ? Une icône dont on ne devine
   pas l'outil sans sa bulle, dis laquelle. Et sur l'écran du Mac, le trait est-il net ?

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

Dans l'issue que cite la demande de fusion, pour chaque machine : tes réponses aux sept points,
ce qui gêne, le `sha256`, et tout message d'erreur.
