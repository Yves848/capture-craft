# Répercuter une correction

Les issues #267 à #278 couvrent le dépôt d’une image protégée, les références
Markdown, les brouillons de tickets et la révision de plusieurs documents.
Tout se passe sur l’ordinateur. Aucune connexion à une forge n’est requise.

## Choisir les vues

Dans l’éditeur, ouvre le menu de **Copier** ou la palette d’actions et choisis
**Répercuter une correction**. L’atelier prend un instantané de la capture
ouverte avec ses annotations et ses masques. Depuis la bibliothèque, passe par
**•••** ou le menu contextuel. Sélectionne d’abord l’ancienne capture puis la
correction. Avec une seule sélection, charge la correction dans l’atelier.
Sans sélection, les deux vues du billet Paris–Lyon sont déjà en place.

Vérifie les pixels avant toute copie. L’éditeur utilise le rendu protégé et le
filigrane d’enregistrement. Le profil Confidentiel ferme l’atelier. Un changement
de profil, une illustration à revoir ou un contrôle de partage bloquant oblige
à reprendre le travail dans l’éditeur. Pour un fichier PNG autonome, seule
l’image fournie est disponible. Un document Capture-Craft doit rester avec son
origine. La ligne de commande travaille sur ces fichiers, sans les profils
interactifs de l’éditeur. Un PNG exporté est opaque, sans calques ni pixels
cachés par la transparence.

## Déposer et joindre

1. Choisis **Markdown** et **Choisir le Markdown…**. Le document doit exister.
   Pour une pièce jointe, sélectionne **GitLab**, **GitHub** ou **Jira**, puis
   un dossier. Pour répondre à un ancien ticket, charge la capture corrigée
   comme capture à déposer et coche **Préparer un complément à une preuve figée**.
2. Décris l’information importante en une ligne. Donne un nom sans extension
   (64 octets au plus, lettres, chiffres, tirets, espaces et traits de soulignement).
   Choisis la taille réelle, une bordure de 10 pixels ou la demi-taille.
   **Favoris** mémorise le dossier, la cible, le nom et le rendu sur cet appareil.
   Après rappel, sélectionne à nouveau l’article. Retirer un favori conserve les fichiers.
3. **Vérifier le lot** affiche les destinations et le lien ou le brouillon exact.
   Relis aussi le texte, qui peut révéler ce que le masque cache. Coche le
   contrôle et clique sur **Créer les fichiers**. Les collisions sont numérotées.
4. **Copier le lien** place le lien relatif avec son texte alternatif dans le
   presse-papiers. Colle-le dans le Markdown toi-même. Le dépôt laisse l’article
   intact. Pour un ticket, joins le PNG puis adapte le lien du brouillon au lien
   fourni par la forge. GitLab et GitHub reçoivent du Markdown, Jira un fichier
   texte en notation wiki. L’envoi et la publication restent manuels.

La description du ticket s’affiche telle que tu l’as saisie : les signes que la
destination interpréterait sont échappés selon ses propres règles. Pour Jira, colle
le brouillon en mode **Texte**. En mode visuel, les échappements restent visibles.
Une adresse `http://` ou `https://` garde ses signes et reste cliquable. Si un signe
à échapper la touche, une espace les sépare. Laisse une espace entre une adresse et
une émoticône. Sur GitHub, deux `$` dans la même description peuvent encore
s’afficher en formule. Les [essais de la pièce jointe](verification-270.md)
détaillent ces règles et ce qui n’a pas été vérifié.

## Actualiser les documents

Choisis le plus petit dossier qui contient les documents et leurs images.
**Rechercher les usages** examine les fichiers UTF-8 `.md` et `.markdown` et
les images PNG dans ce dossier et ses sous-dossiers. Les liens locaux relatifs
peuvent contenir des espaces encodés et remonter dans le dossier autorisé.
Une image placée dans une note de bas de page compte comme les autres. Un lien
dont la casse ou les accents s’écrivent autrement que le nom du fichier est suivi
quand le système l’ouvre, sous macOS et Windows.
Les URL, les répertoires cachés, les liens symboliques, le HTML et les exemples
de code restent hors de l’analyse. Les usages de la bibliothèque sont des indices
affichés à part. Ils n’autorisent aucune exploration supplémentaire.

Chaque occurrence a un numéro, un document, une ligne et un état.

- **À actualiser** identifie les pixels de départ ou un export dont le journal
  connaît la source et le contenu. **Déjà à jour** reconnaît la correction.
- **Déplacement possible**, **Image absente**, **Plusieurs images possibles** et
  **Modifiée ailleurs** demandent un rattachement explicite. Une absence peut
  concerner une autre illustration. Ne la rattache qu’après avoir vérifié le
  contexte. Une simple ressemblance de nom ne sélectionne rien.
- **Preuve figée** protège les documents des tickets et compléments du journal,
  ainsi que les fichiers `ticket.md`, `ticket-…` et `complement-…` de l’essai.
  Une preuve renommée ou importée sous un autre nom peut perdre ce repère.
  L’atelier laisse toujours les fichiers existants en place.

Compare les vues et parcours les occurrences avec **Suivant**. La lecture
locale peut rapprocher une ligne disparue d’une seule ligne au même endroit
dans la correction. **Utiliser la suggestion** ne touche que l’occurrence
affichée. Le texte alternatif et le paragraphe simple immédiatement avant une
image isolée sont modifiables. Vérifie manuellement les autres paragraphes, les
titres et les listes. Corrige ou conserve les libellés, puis coche **Créer une
révision pour cet usage**. Une nouvelle saisie remet ce choix à zéro. Une image
sans texte alternatif demande d’en écrire un.

Seuls les mots que tu changes sont réécrits. Une entité comme `&nbsp;`, un signe
échappé, une adresse ou la mise en forme du texte alternatif restent tels quels.
Le champ de la légende montre le Markdown du document. Ce que tu y ajoutes
s’affiche comme tu l’as saisi, sans devenir une mise en forme.

Contrôle les extraits et déplie les révisions pour les relire. Le lot produit
un nouveau document par article sélectionné et une image partagée par dossier
de sortie. Une référence partagée devient un lien direct pour l’occurrence
retenue. Un article qui utilisait deux fois la même image peut donc conserver
l’ancienne à un endroit et présenter la nouvelle à l’autre. Les noms utilisent
`-v2`, puis un numéro libre. Après un changement extérieur, relance l’analyse
et vérifie les choix avant de demander une nouvelle création.

## Historique et retrait

Choisis le même dossier que lors de la création. **Historique** montre les lots,
leurs dates et leurs fichiers. Le journal privé est rangé à côté de la
configuration, dans `diffusion`. Il conserve les noms relatifs et empreintes
des fichiers, sans les captures ni le texte des articles. Les favoris contiennent
les chemins locaux. Ne communique ni le journal ni les favoris.

Le retrait se confirme séparément. Toute sortie absente ou modifiée, ou tout
autre document Markdown du dossier qui appelle un fichier créé, par une image, un
simple lien ou une note de bas de page, bloque le retrait. Un lot retiré disparaît
aussi des liens connus de la bibliothèque. Une utilisation hors du dossier, dans du HTML ou dans un
ticket distant reste invisible. Vérifie ces usages toi-même. Les fichiers
retirés sont conservés à côté sous des noms cachés `.ccraft-…retire`. Le retrait
ne vaut donc pas effacement de données sensibles. Le dossier doit accepter les
liens physiques. Le contrôle porte sur les fichiers locaux, sans verrouiller les
autres logiciels. Sauvegarde le projet avant une opération importante.

## Avec ccraft

```text
ccraft diffusion deposer SOURCE DOCUMENT.md --texte DESCRIPTION [--nom NOM] [--style STYLE]
ccraft diffusion ticket SOURCE DOSSIER --texte DESCRIPTION --cible gitlab|github|jira [--complement] [--anglais] [--nom NOM] [--style STYLE]
ccraft diffusion examiner AVANT APRES DOSSIER [--ocr fra]
ccraft diffusion actualiser AVANT APRES DOSSIER --choix 1,2 [--rattacher 2] [--texte DESCRIPTION] [--ancien TEXTE --nouveau TEXTE] [--nom NOM] [--style STYLE]
ccraft diffusion historique DOSSIER
ccraft diffusion annuler DOSSIER LOT
```

- `SOURCE`, `AVANT` et `APRES` acceptent un PNG autonome ou un document
  Capture-Craft. Le nom par défaut est `capture`. Les styles sont `simple`
  (par défaut), `cadre` et `compact`. Le brouillon de ticket est en français
  sauf avec `--anglais`. L’examen ne lance Tesseract que sur demande avec
  `--ocr` et une langue installée. Les propositions restent facultatives.
- Les réponses sont en JSON. `--details` ajoute, selon l’action, les chemins
  relatifs, textes, suggestions et **documents révisés entiers**. Réserve
  cette option à une console privée. Les numéros commencent à 1 et dépendent
  du dernier examen du dossier. Vérifie les noms dans la simulation.
- `--ancien` et `--nouveau` remplacent littéralement toutes les occurrences du
  libellé dans les champs des seuls usages cochés. Scinde les lots pour des
  remplacements différents. Rattache explicitement chaque référence incertaine.
- `--texte` donne un texte alternatif aux usages cochés qui n’en ont pas, et à eux
  seuls. Sans lui, le refus `Texte` donne leurs numéros dans le champ `usages`.
- Pour déposer, préparer un ticket, actualiser ou annuler, simule d’abord.
  Après accord sur l’aperçu, reprends la même commande avec
  `--confirmer VISA`, où VISA est le champ `confirmation` de la simulation.
  Relis `ecrit` et garde le champ `lot`. Le code 0 indique une opération réussie,
  1 un refus, 2 une syntaxe invalide et 3 un accord périmé.
- Réduis le périmètre si un plafond est atteint. L’analyse accepte 25 000 entrées,
  24 niveaux, 2 000 articles de 4 Mio au plus, 4 096 usages et 512 Mio lus.
  Un lot est limité à 256 fichiers et 256 Mio. Une image source est limitée à
  48 mégapixels binaires. Une erreur de lecture peut interrompre l’analyse.

Essaie sur une copie de `essai/diffusion`. Le document `achat.md` et la fiche
`support.md` partagent le même billet que la preuve `ticket-84.md`.
