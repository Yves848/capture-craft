# Le site de Capture-Craft

Le site public de l'outil : une page de présentation, un guide et une page de téléchargement,
en français et en anglais. Il est servi sous <https://capture-craft.yg-devworks.com/>. Les
choix techniques et leurs raisons sont dans
l'[ADR 0016](../docs/adr/0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md),
la direction visuelle dans [DESIGN.md](DESIGN.md) et le parcours de la page d'accueil dans
[BRIEF.md](BRIEF.md).

Il ne faut que node, sans aucun paquet à installer. Le site est construit et contrôlé sous
node 26 ; une version plus ancienne n'a pas été essayée.

## Commandes

```sh
node site/construire.mjs          # construit site/dist/
node site/servir.mjs              # aperçu sur http://localhost:4600/, avec les en-têtes de production
node site/servir.mjs --lan        # le même, joignable depuis un autre poste du réseau local
node --test site/test/            # les contrôles, que lance aussi scripts/verifier.sh
bash site/deploy/mise-en-ligne.sh # publie (voir plus bas)
```

L'aperçu ne construit pas : relancer `construire.mjs` après chaque modification.
`servir.mjs` envoie la même politique de sécurité que le serveur en ligne. Une page qui
l'enfreint casse donc dès l'aperçu, dans la console du navigateur.

## Ce qu'il y a dedans

| Chemin | Rôle |
|---|---|
| `site.json` | Le domaine, l’éditeur affiché dans les deux langues, les pages, les adresses du dépôt et du flux des versions, `version`, la version publiée que le site propose, et `systemes`, ceux que les données structurées annoncent |
| `langues/fr.json`, `langues/en.json` | Textes communs, pages et fiches à mise en page spécifique. Le français est la langue source |
| `guide/plan.json` | Rubriques, ordre, état de publication, illustrations, commandes et renvois |
| `guide/fr.json`, `guide/en.json` | Procédures pas à pas et noms des rubriques |
| `manuel.mjs`, `actifs/guide.js` | Construction du guide HTML et navigation interactive |
| `gabarits/page.html` | L'enveloppe commune : tête, en-tête, pied |
| `gabarits/accueil.html`, `guide.html`, `telecharger.html` | Le contenu des trois pages |
| `gabarits/racine.html`, `404.html` | Le choix de la langue à la racine, et la page d'erreur bilingue |
| `gabarits/fragments/` | Les morceaux inclus, dont les dessins (`symboles.html` porte les scènes) |
| `actifs/site.css`, `actifs/site.js` | Le style et le comportement du site. Le site ne copie aucun code tiers |
| `icones.json` | Les icônes de l'application, écrites par [`scripts/icones/au-trait.py`](../app/icones/README.md) en même temps que les siennes. Ne se modifie pas à la main |
| `actifs/icones/` | Les licences des deux jeux d'icônes, liées depuis le pied de page |
| `actifs/mode.js` | Le mode clair ou sombre, posé dans `<head>` avant le premier rendu : le système, ou le choix du bouton de l'en-tête |
| `actifs/images/captures/` | Les vues principales issues de [capturer.mjs](../scripts/captures/README.md) et les captures des ateliers sur des exemples fictifs |
| `actifs/films/` | Le film de l'accueil dans chaque langue, et son image d'attente. Fait par l'application, avec [enregistrement.py](../scripts/captures/README.md#un-enregistrement) |
| `actifs/images/partage-fr.jpg`, `partage-en.jpg` | L'image que montre un lien partagé, faite par [partage.mjs](../scripts/captures/README.md#limage-dun-lien-partagé). À refaire quand l'ouverture de l'accueil change |
| `actifs/polices/` | Inter pour le texte et les titres, JetBrains Mono pour les noms de fichiers et le code. `licences.txt` renvoie aux licences OFL 1.1 |
| `test/site.test.mjs` | Les contrôles |
| `deploy/` | La mise en ligne |

## Tenir le guide à jour

1. Dans `guide/plan.json`, choisir une rubrique et ajouter un identifiant unique. Il donne
   l’ancre publique et reste identique dans les deux langues. Les identifiants de `voir`
   désignent les fiches liées. Les numéros de tickets figurent dans `issues`. Affecter
   `"essai": true` aux fonctions qui ne sont pas encore dans les téléchargements publics.
2. Ajouter la même fiche dans chaque fichier de langue du guide. Renseigner `titre`, `intro`,
   au moins trois `etapes` et une `note`. Le rendu échappe le texte et accepte le gras entre
   deux paires d’astérisques et le code entre accents graves. Placer les commandes identiques
   dans les deux langues dans le champ `code` du plan.
3. Pour les fiches à tableaux, conserver la structure de `gabarits/fragments/fiches.html`
   et les traductions sous `guide` dans les dictionnaires généraux. Le marqueur
   `<!-- fiche id="annoter" -->` sépare deux fiches.
4. Le champ `image` nomme un PNG de `actifs/images/captures/` sans suffixe de langue.
   Le fichier français se termine par `-fr.png` et le fichier anglais par `-en.png`.
   Si seule la capture française existe, préciser `"langueImage": "fr"`. Vérifier les
   informations visibles avant de copier un écran d’essai. Les trois PNG de
   `actifs/images/exercice/` reproduisent exactement les fichiers fictifs de `essai/recette/`.
5. Essayer les liens `/fr/guide/#recette`, `/en/guide/#recette` et `/fr/guide/?v=essai`.
   Quand toutes les fiches sont publiées, les filtres de version disparaissent et les anciens
   liens avec `?v=essai` restent utilisables. Quand des fiches en essai sont ajoutées, vérifier
   les deux filtres. Pour un exercice qui utilise `essai/`, le champ `"exemples": true` de la
   fiche propose uniquement ce sous-dossier public au tag de la version. Vérifier le ZIP
   sur GitLab avant la mise en ligne. Vérifier la recherche « geometrique bouton », le changement de langue,
   l’impression et le retour du navigateur. Sur téléphone, ouvrir le sommaire et agrandir
   une capture. Sans scripts, vérifier qu’on peut encore suivre les renvois.

## Les gabarits

Huit formes, toutes entre doubles accolades. Une forme inconnue ou une clé absente arrête la
construction, qui dit où.

| Forme | Ce qu'elle rend |
|---|---|
| `{{t accueil.titre}}` | Le texte de la clé, dans la langue de la page (le HTML y est permis) |
| `{{lien guide#annoter}}` | Un lien relatif vers une page du site, dans la même langue |
| `{{actif site.css}}` | Un lien relatif vers un fichier de `actifs/` |
| `{{config depot}}` | Une valeur de `site.json` |
| `{{#si cle}}…{{sinon}}…{{/si}}` | L'un ou l'autre, selon une valeur de `site.json`, nulle ou non |
| `{{inclure entete}}` | Un fragment de `gabarits/fragments/` |
| `{{icone viseur}}` | Une icône de l'application, dans la couleur du texte |
| `{{var contenu}}` | Une valeur calculée par la construction |

Un texte de dictionnaire peut lui-même contenir `{{lien …}}` ou `{{config …}}`.

## Ce qui est interdit, et pourquoi

- **Pas de script, de `<style>`, d'attribut `style` ni d'attribut `on…` dans le HTML.** La
  politique de sécurité (`default-src 'self'`) les bloque en ligne, sans erreur visible ailleurs
  que dans la console. Le script pose les styles par `element.style.setProperty`.
  Seule exception, `<script type="application/ld+json">` : une donnée, que le navigateur
  n'exécute pas.
- **Pas de lien vers un exécutable, ni vers une release, hors de la version de `site.json`.**
  Les boutons de Télécharger mènent aux archives de son tag, sous les noms que leur donne
  `scripts/publier-version.sh` ([ADR 0015](../docs/adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)).
  Pas de `permalink/latest` : le site dirait une version et en servirait une autre.
- **Pas de tiret cadratin** dans le texte.
- **Pas de raccourci sur la rangée des chiffres ni sur un symbole décalé** : les claviers
  visés sont aussi des AZERTY. Les touches de l'essai sont des lettres.

Les contrôles de `test/` tiennent ces règles, et aussi les suivantes :

- mêmes clés dans chaque langue, aucune clé inutilisée ;
- tous les liens et ancres internes résolus ;
- chaque titre, racine comprise, long de 15 à 65 caractères et propre à sa page ;
- `hreflang` réciproques ;
- chaque page donne sa propre adresse de référence (`canonical`), la racine comprise ;
- même politique de sécurité dans `servir.mjs` et dans `deploy/mise-en-ligne.sh` ;
- chaque script, feuille et image de partage que les pages citent reçoit son empreinte à la mise en ligne ;
- chaque page, la racine comprise, porte le titre, le texte et l'image (1200 × 630) d'un lien partagé ;
- les deux blocs du mode sombre (choix du visiteur, système) déclarent les mêmes jetons ;
- `mode.js` se charge dans `<head>`, sans `defer`, avant la feuille de style ;
- `version` a sa section dans `CHANGELOG.md`, donc un tag ;
- la racine et les deux accueils décrivent l'application en JSON-LD, avec la version et les
  systèmes que la page Télécharger annonce ;
- la réécriture du bloc Caddy, rejouée sur un Caddyfile partagé ;
- la clé de `SITE_SSH_KEY`, seule présentée à chaque connexion, et refusée si elle manque.

## Ajouter une langue

1. Copier `langues/fr.json` en `langues/<code>.json` et traduire chaque valeur, y compris les
   segments d'adresse `pages.*.chemin`.
2. Traduire aussi `guide/fr.json` dans `guide/<code>.json` et fournir les vues localisées.
3. Ajouter le code à `langues` dans `site.json`.
4. Lancer `node --test site/test/` pour repérer les clés manquantes ou en trop.

## Quand une version sort

Une version se publie par un tag, dont le pipeline crée la release et dépose les archives des
trois systèmes ([Publier une version](../docs/publier-une-version.md)). Le site ne le voit
pas de lui-même : il proposerait encore la précédente. Une fois la release en ligne sur la
page *Releases* du projet, par une demande de fusion :

1. `version` reçoit le numéro publié dans `site.json`, sans le `v` (`"0.2.0"`). Les boutons
   de téléchargement mènent aux archives de ce tag ; les textes qui citent la version
   (`{{config version}}`) et les données structurées la suivent ;
2. si la version change ce que le site décrit (un système de plus, la signature sous
   Windows, la capture sous Linux), les textes changent dans la même demande, en français et
   en anglais : `telecharger.*`, `accueil.ouverture`, `accueil.plaque`, `accueil.etat`,
   `accueil.questions`. Un système exigé qui change se corrige aussi dans `systemes` de
   `site.json`.
3. Dans `guide/plan.json`, passer à `"essai": false` les seules fiches dont les fonctions sont
   désormais publiées. Conserver leurs numéros de tickets, retirer le repère des liens
   correspondants sur l’accueil et revérifier textes et captures dans les deux langues.
4. L'annonce en tête de l'accueil (`accueil.ouverture.annonce`) et la légende du film
   (`accueil.filmer.legende`) nomment leur version en toutes lettres : elles ne suivent pas
   `version`. Annoncer la nouveauté suivante, ou retirer l'annonce.

Puis republier. Avant d'envoyer quoi que ce soit, la mise en ligne essaie chaque lien vers
la release : une version portée dans `site.json` avant la fin du pipeline de son tag est
refusée, plutôt que publiée avec des boutons morts.

## La mise en ligne

Le site est servi par le Caddy du homelab, comme celui de Lineside.

```sh
cp site/deploy/deploy.env.example site/deploy/deploy.env   # puis y écrire SITE_HOST, la cible SSH
bash site/deploy/mise-en-ligne.sh
```

Si l'hôte refuse la clé par défaut du poste (`Permission denied (publickey)`), `deploy.env` nomme
la bonne dans `SITE_SSH_KEY`, par exemple `"$HOME/.ssh/id_ed25519_homelab"`. Elle seule est alors
présentée. Vide, ssh choisit parmi ses clés et celles de l'agent.

Le script refuse de publier dans six cas :

- `SITE_SSH_KEY` ne nomme pas un fichier lisible ;
- le domaine ne résout pas ;
- `site/` a des modifications non commitées ;
- un contrôle échoue ;
- Caddy refuse la nouvelle configuration, validée sur sa copie : le Caddyfile en service n'est
  pas touché ;
- `caddy-backup` refuse de sauvegarder.

Sur le proxy, le script suit sa politique de sauvegarde (`/etc/caddy/POLITIQUE-SAUVEGARDES.md`) :
la copie du Caddyfile passe par `caddy-backup`, dans `/var/backups/caddy`, et jamais dans
`/etc/caddy` ; le travail se fait dans `/dev/shm`, effacé au `shred`. `caddy-backup` refuse
tant qu'une copie traîne dans `/etc/caddy`, même laissée par un autre site : il faut alors la
ranger, pas passer outre. Si Caddy ne recharge pas, le Caddyfile est restauré depuis cette
sauvegarde.

Chaque publication est une release datée sous `/var/www/capture-craft/releases/`. Le lien
`current` bascule d'un coup, et les cinq dernières releases sont gardées. Revenir en
arrière, c'est refaire ce lien vers une release précédente.

`deploy.env` décrit un réseau privé : il n'est pas versionné.
