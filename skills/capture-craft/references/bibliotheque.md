# Retrouver une capture dans la bibliothèque

L'application Capture-Craft range chaque capture dans sa **bibliothèque**, un dossier
ordinaire : on y lit tout sans l'outil. Tu y cherches, tu en sors une copie ; **tu n'y écris
jamais** — l'application y tient quatre fichiers par capture, qu'elle réécrit et jette
ensemble, et une capture à moitié modifiée par un autre qu'elle s'y verrait mal.

## Où elle est

La variable d'environnement `CAPTURE_CRAFT_BIBLIOTHEQUE`, si elle est posée. Sinon, le
dossier `Capture-Craft` du dossier des images de l'utilisateur :

| Système | Dossier |
|---|---|
| macOS | `~/Pictures/Capture-Craft` — le Finder l'affiche « Images » |
| Windows | `Capture-Craft` dans le dossier que donne `[Environment]::GetFolderPath('MyPictures')` en PowerShell — souvent `%USERPROFILE%\Pictures`, mais OneDrive le déplace parfois |
| Linux | `Capture-Craft` dans le dossier que donne `xdg-user-dir PICTURES` |

## Ce qu'elle contient

```text
Capture-Craft/
  2026-11/
    2026-11-19 14.02.11 Safari.png        l'image visible : aplatie, prête à partager
  .originaux/                             caché
    2026-11/
      2026-11-19 14.02.11 Safari.png      l'image d'origine, sous les annotations et les masques
      2026-11-19 14.02.11 Safari.json     le document, avec sa provenance
      2026-11-19 14.02.11 Safari.txt      le texte lu dans l'image d'origine
```

Le nom dit l'instant de la capture, à la seconde, et l'application qui était dessous ; un
nombre s'y ajoute quand deux captures tombent la même seconde. L'image visible et son
document se retrouvent par leur nom : même mois, même nom.

## Chercher

- **Par date ou par application** : les noms des fichiers suffisent — liste le dossier du
  mois, la plus récente est la dernière par ordre alphabétique.
- **Par le titre d'une fenêtre** : il n'est que dans le document, champ
  `provenance.fenetre`. Cherche-le dans `.originaux/*/*.json`.
- **Par ce que l'image montre** : le texte que l'application y a lu est dans
  `.originaux/*/*.txt`. Sa première ligne, `capture-craft/texte 1 sha256=…`, dit sur quelle
  image d'origine il a été lu ; le texte suit, une ligne de l'écran par ligne. Ne te fie qu'à
  un texte dont l'empreinte est celle de `origine.sha256` dans le document du même nom :
  sinon l'image a changé depuis, et l'application le relira. Une capture récente, ou prise
  sous Linux, peut ne pas encore avoir de texte : dis-le plutôt que « rien ne correspond ».
  Ce texte dit aussi ce que les masques cachent : ne le recopie pas dans ce que tu rends.
- **Plusieurs candidates** : montre-les à l'utilisateur — nom, application, fenêtre — et
  laisse-le choisir, plutôt que de prendre la plus probable.

## Partager

L'**image visible** est celle qui se partage : déjà aplatie, masques compris, avec le
filigrane que l'utilisateur a réglé pour l'enregistrement. Ne partage jamais un fichier de
`.originaux` : l'original est l'image d'avant les masques.

Personne n'a forcément relu cette capture : avant de la joindre, passe-la en revue comme le
dit `SKILL.md`, section *Masquer*. S'il faut y ajouter un masque ou une annotation,
**travaille sur une copie**, hors de la bibliothèque :

1. copie le document **et** son original, ensemble, dans ton dossier de travail — le
   document désigne l'original par son seul nom, il le retrouve à côté de lui ;
2. ajoute tes annotations au document copié : celles qu'il porte déjà restent ;
3. `ccraft rendre` vers un fichier hors de la bibliothèque, et rends ce fichier.

La capture de la bibliothèque reste telle qu'elle était. Si l'utilisateur veut l'y modifier,
l'éditeur de Capture-Craft le fait.
