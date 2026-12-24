# Retrouver et classer des captures

Utilise la commande §ccraft bibliotheque§. Elle fonctionne localement, sans écran. Garde le registre, le cache et tous les originaux privés. Ne modifie jamais directement les fichiers de la bibliothèque.

## Où elle est

La variable d'environnement `CAPTURE_CRAFT_BIBLIOTHEQUE`, si elle est posée. Sinon, le
dossier `Capture-Craft` du dossier des images de l'utilisateur :

| Système | Dossier |
|---|---|
| macOS | `~/Pictures/Capture-Craft` — le Finder l'affiche « Images » |
| Windows | `Capture-Craft` dans le dossier que donne `[Environment]::GetFolderPath('MyPictures')` en PowerShell — souvent `%USERPROFILE%\Pictures`, mais OneDrive le déplace parfois |
| Linux | `Capture-Craft` dans le dossier que donne `xdg-user-dir PICTURES` |

## Lire sans modifier

Remplace RACINE par ce dossier et ID par un identifiant issu de l’inventaire. Cite les chemins qui contiennent des espaces suivant le shell. L’aide embarquée donne le format des filtres, des actions et des réponses.

```sh
ccraft aide bibliotheque
ccraft bibliotheque inventaire RACINE --debut 0 --limite 50
ccraft bibliotheque rechercher RACINE --texte commande --projet Support
ccraft bibliotheque collections RACINE
ccraft bibliotheque rechercher RACINE --collection Incidents
ccraft bibliotheque rechercher RACINE --criteres filtres.json
ccraft bibliotheque usages RACINE --id ID
ccraft bibliotheque doublons RACINE
ccraft bibliotheque stockage RACINE
```

Vérifie `complet` et `total`. Une lecture partielle rend le code 3. Elle ne permet pas de conclure à l’absence d’une prise ou d’un usage. Le code 1 signale un refus et le code 2 des arguments invalides. Un rapprochement visuel ne permet jamais de supprimer ou de remplacer un document. Les usages connus se limitent à ce que Capture-Craft a pu enregistrer.

L’OCR peut retrouver un mot sous un masque. N’en reproduis ni extrait ni suggestion. Pour un terme sensible, préfère un fichier temporaire privé passé par `--criteres` à un argument enregistré dans l’historique du terminal. Ne copie aucun texte des fichiers de travail dans une réponse. Une note privée est exclue des recherches ordinaires.

## Préparer puis appliquer une décision de classement

```sh
ccraft bibliotheque classer RACINE --id ID --modification action.json
ccraft bibliotheque classer RACINE --id ID --regles
ccraft bibliotheque classer RACINE --id ID --modification action.json --appliquer PLAN
```

Les deux premières commandes simulent. Ne lance la troisième que pour le classement explicitement demandé, après vérification de la sélection, des actions et du bilan. Reprends le `plan` de la simulation correspondante. Ne contourne jamais un blocage avec un déplacement manuel. Avec `--regles`, `conflit` donne le rang et le nom des règles qui se contredisent : cite-les, la personne les corrige dans la fenêtre de bibliothèque. Les fichiers restent groupés. Le nettoyage exige la confirmation de la personne dans la fenêtre de bibliothèque.

## Retrouver un rendu partageable

```sh
ccraft bibliotheque inventaire RACINE --id ID --chemins
```

Seul `chemin` désigne un PNG visible contrôlé. Il est relatif à RACINE. Si ce champ est absent ou nul, demande un nouvel export dans l’éditeur. N’utilise ni `.originaux` ni `.classement` comme solution de repli. Examine les pixels et les éventuelles zones sensibles avant tout partage. Le nom du fichier et le projet peuvent aussi révéler un renseignement privé.
