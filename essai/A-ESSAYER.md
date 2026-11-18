# Version testable de Capture-Craft

- **Construite depuis :** {{VERSION}}
- **Le :** {{DATE}}

Une version à essayer sur ta machine, pas une version à distribuer : les exécutables ne sont
pas signés.

## Ce que c'est

**Pas encore l'application.** `ccraft` est le moteur de Capture-Craft, en ligne de commande,
sans fenêtre : il lit un document — une capture, et la liste de ses annotations en JSON — et
écrit l'image annotée. L'application s'en servira pour dessiner ; elle attend le choix de sa
boîte à outils graphique (A-3 d'AMELIORATIONS.md), qui attend les essais du prototype (#2).

Cette version sert à vérifier que ta machine dessine exactement la même image que celle qui
l'a construite. Le JSON que la commande affiche est un compte rendu pour les scripts : ici,
seul son `sha256` compte.

## Ce qu'elle contient

| Fichier | Ce que c'est |
|---|---|
| `macos/ccraft` | La ligne de commande pour macOS 13 ou plus récent, Apple Silicon et Intel |
| `windows/ccraft.exe` | La même pour Windows 11, processeur Intel ou AMD |
| `linux/ccraft` | La même pour Linux |
| `essai/capture.png`, `essai/capture.json` | Une capture factice — rien de réel — et son document annoté, qui emploie chaque annotation que le cœur connaît |
| `attendu/aplatie.png` | L'image que donne cet essai sur la machine qui a construit la version |
| `SHA256SUMS` | Les empreintes des trois exécutables |

## Nouveau dans cette version

L'annotation **texte** : une police embarquée, Inter, dessinée par l'outil lui-même — jamais
une police du système. Deux textes dans l'essai : « Commande perdue », en gras, avec un
liseré blanc, et une ligne grise en bas à droite, avec guillemets, apostrophe et espace
insécable.

## Préparer, une fois

**macOS**, dans le Terminal, depuis le dossier décompressé :

```sh
chmod +x macos/ccraft
xattr -d com.apple.quarantine macos/ccraft
```

La seconde ligne est nécessaire parce que l'exécutable n'est pas signé : sans elle, macOS
refuse de le lancer. Si elle répond « No such xattr », il n'y a rien à faire.

**Windows**, dans PowerShell, depuis le dossier décompressé :

```powershell
Unblock-File windows\ccraft.exe
```

## Essayer

```sh
macos/ccraft rendre essai/capture.json --sortie aplatie.png          # macOS
windows\ccraft.exe rendre essai\capture.json --sortie aplatie.png    # Windows
```

## Ce qu'il faut regarder

1. **La commande réussit**, et le JSON qu'elle affiche a pour `sha256` :

   ```
   {{EMPREINTE}}
   ```

   Si c'est le cas, ta machine dessine exactement les mêmes pixels que celle qui a construit
   la version : « le même outil partout » tient, texte compris. Sinon, ce n'est pas un échec
   de l'essai, c'est ce qu'il cherche à savoir — rends le JSON.
2. **Ouvre `aplatie.png`** à côté d'`attendu/aplatie.png` — sous macOS,
   `open aplatie.png attendu/aplatie.png`. Le texte est-il net et juste —
   accents, guillemets « », apostrophe, € ? Les trois masques cachent-ils l'adresse IP, le
   courriel et le jeton ?
3. **Un refus.** Dans `essai/capture.json`, remplace « perdue » par un emoji, puis relance :
   la commande doit refuser, avec le code de retour 1, en nommant le caractère, et ne rien
   écrire.

## Ce qu'il faut rendre

Dans l'issue que cite la demande de fusion, pour chaque machine : le JSON affiché, les
réponses aux trois points, et tout message d'erreur.
