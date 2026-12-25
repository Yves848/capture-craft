# Plan de diffusion — faire connaître Capture-Craft

- **Date :** 2026-12-13 (issue #77).
- **Relevé :** ce jour-là, dans le dépôt, l'environnement des agents et le web. Pour chaque canal,
  son état tel qu'il est ces jours-là, et la décision retenue ou écartée ; les états changent vite,
  ils valent pour ces jours-là.
- **Statut :** rédigé. Sept canaux servent ou sont prêts à servir ; deux sont écartés ; trois gestes
  attendent Yves — le miroir GitHub, la publication LinkedIn, la publication YouTube.

## En bref

1. **Le site, le dépôt, le skill, les tags et ArtCraft servent.** Le site est en ligne en français
   et en anglais, à la 0.14.0 ; des agents illustrent leurs tickets par le skill ; chaque version est
   partie par tag, jusqu'à la 0.14.0 ; le premier message à ArtCraft est parti le 2026-11-20.
2. **L'article LinkedIn et la vidéo YouTube sont prêts, et la publication est l'étape d'Yves.**
   Aucune adresse de post ni de vidéo n'a été trouvée le jour du relevé : la page à copier (issue
   #76) et le kit champ par champ (issue #72) attendent ses comptes.
3. **Le MCP et le plugin Claude sont écartés.** Pas de serveur MCP : `ccraft` suffit à un agent qui
   a un terminal ([ADR 0027](adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)).
   Pas de plugin pour l'instant : le skill atteint déjà les agents par le dépôt et les archives, et
   une place de marché se poserait sur le miroir GitHub, qui n'existe pas encore.
4. **Le miroir GitHub (A-26) conditionne trois canaux** — l'entrée au lanceur d'ArtCraft, une place
   de marché de plugins, des *releases* lisibles par des outils que nous ne tenons pas. C'est ce qui
   attend d'Yves, avec les deux publications.

## Les canaux

| Canal | Décision | Ce qu'il porte | État au 2026-12-13 |
|---|---|---|---|
| [Le site](https://capture-craft.yg-devworks.com/) | Retenu | L'entrée des inconnus : télécharger sans compte, le guide, en deux langues | En ligne, 1.1.0 |
| Le dépôt public | Retenu | La référence : code, docs, issues, le fil des tags | Public depuis le 2026-11-18 ([issue #3](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/3)) |
| [Le skill](../skills/capture-craft/SKILL.md) | Retenu | Le canal des agents : la méthode, la boucle, les masques de secrets | Dans chaque archive ; éprouvé par `cli/tests/skill.rs` |
| Les tags de version | Retenu | Le seul canal qui pousse l'outil chez ceux qui l'ont installé | Jusqu'à la v1.1.0 ; les installations cherchent chaque jour |
| [ArtCraft](https://github.com/storytold/artcraft) | Retenu | Le lanceur de l'écosystème Craft et sa communauté | Premier message posté le 2026-11-20 ; demande au lanceur prête, à envoyer (A-25) |
| [L'article LinkedIn](article-linkedin/) | Retenu | Le public des profils et des pairs | Prêt, page à copier ; en attente d'Yves |
| [La vidéo YouTube](presentation/youtube.md) | Retenu | Le geste en 49 secondes, le canal visuel | Kit champ par champ, en français et [en anglais](presentation/youtube.en.md) ; en attente d'Yves |
| Serveur MCP | Écarté | — | [ADR 0027](adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md) : `ccraft` suffit |
| Plugin Claude | Écarté | — | Le skill atteint déjà les agents ; pas de place de marché avant le miroir |
| [Le miroir GitHub](https://github.com/Yves848/capture-craft) | Retenu | Les *releases* du lanceur, la place d'un plugin | Branché le 2026-12-25 (A-26) ; première *release* le même jour, la 1.1.0 |

## Ce que chaque canal retenu porte

### Le site

[L'en ligne](https://capture-craft.yg-devworks.com/fr/), en français et en anglais, à la version
0.14.0 : téléchargement sans compte, le guide, les captures. Il se construit depuis
`site/site.json` et se publie par `site/deploy/mise-en-ligne.sh` — une release datée et un lien
« current », réécrits à chaque publication (ADR 0016). C'est le seul canal qu'un inconnu trouve
sans y être invité : il reste à jour à chaque version, `site/site.json` recevant le numéro, les
textes du site changeant si la version change ce qu'ils décrivent, puis le site republié.

**Action du relevé :** confirmé en ligne et à jour (0.14.0, deux langues). Rien à réparer.

### Le dépôt public

Public depuis le 2026-11-18 (issue #3) : code, docs, ADR, le CHANGELOG qui porte la section de
chaque version, les issues ouvertes au public. C'est la référence derrière tous les autres canaux —
un skill, un article, une release qui renvoient tous au dépôt.

**Action du relevé :** confirmé visible et public dans l'explorateur GitLab. Rien à réparer.

### Le skill

`skills/capture-craft` (SKILL.md et ses références) est le canal des agents : un agent qui a un
terminal s'en sert pour piloter `ccraft` — la boucle `nouveau` → `reperer` → annotations →
`rendre`, la revue des secrets avant qu'une capture sorte, la vérification de chaque masque
([ADR 0027](adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)). Le skill
voyage dans chaque archive et chaque version testable : un agent qui reçoit une archive reçoit le
canal avec elle.

Il est tenu contre `ccraft` par `cli/tests/skill.rs` : chaque exemple JSON du skill se rend, chaque
commande et chaque option qu'il fait taper existent. Vu marcher : sous Linux, un agent qui n'avait
que le skill a préparé la capture d'essai (A-29). **Jamais vus** : le skill chargé de lui-même par
Claude Code sur le Mac ou le PC d'Yves.

**Action du relevé :** couvert par `sh scripts/verifier.sh` ; rien à réparer.

### Les tags de version

Un tag `vX.Y.Z` sur `main` déclenche tout : le pipeline construit les trois systèmes, crée la
release et y met les archives ; les installations cherchent la dernière release chaque jour et
l'installent (ADR 0026). C'est le seul canal qui *pousse* l'outil — tous les autres attendent qu'on
vienne le chercher. Seize versions, correctifs compris, ont ainsi été posées, jusqu'à la v0.14.0 ;
la forme des archives et l'équipe Developer ID sont un contrat avec chaque installation
([docs/publier-une-version.md](publier-une-version.md)).

**Action du relevé :** le fil des tags confirmé jusqu'à la v0.14.0. Chaque future version repasse
ici par sa demande de fusion et son tag.

### ArtCraft

Une « community app » du lanceur d'ArtCraft, comme SolidCraft et MailCraft, que seul un mainteneur
peut accepter : la décision se prend et se motive sur GitHub, en public. Le premier message est
parti — le commentaire prêt posté le 2026-11-20 depuis le compte d'Yves sur
[artcraft#2148](https://github.com/storytold/artcraft/issues/2148). L'entrée au lanceur, elle,
dépend de deux choses : le miroir GitHub aux *releases* lisibles par le lanceur (A-26) et l'anglais
d'abord (A-27) ; le brouillon de la demande est dans [docs/analyse/artcraft.md](analyse/artcraft.md).

**Action du relevé :** confirmé posté (vérifié le jour du relevé, sur la page de l'issue GitHub).
Rien à renvoyer.

### L'article LinkedIn

Prêt depuis la 0.12.0 : l'article ([article.md](article-linkedin/article.md)), la page à copier
(`a-copier.html`, issue #76 — chaque passage se copie d'un bouton, avec ses titres et ses images),
et la publication qui le partage ([publication.md](article-linkedin/publication.md)). Aucune
adresse de post n'a été trouvée le jour du relevé, dans le dépôt ni sur le web : **prêt, pas posté**.
La publication est une étape du compte LinkedIn d'Yves ; elle ne se fait pas depuis la machine de
développement.

**Action du relevé :** état consigné ici. La publication attend Yves ; une fois postée, son adresse
rejoint le site et le CHANGELOG.

### La vidéo YouTube

Le kit champ par champ est prêt ([presentation/youtube.md](presentation/youtube.md), issue #72) :
titre, chapitres sous le lecteur, sous-titres, miniature, le commentaire épinglé, le post qui
annonce la vidéo. Aucune vidéo publique n'a été trouvée par la recherche du relevé — mais le kit
dit de publier d'abord en *Non répertoriée*, donc l'absence de la recherche ne prouve pas qu'elle
n'est pas en ligne : à vérifier sur la chaîne d'Yves. Le dépôt porte, lui, sa démonstration de
49 secondes (`presentation/presentation.mp4`, lié depuis le README).

**Action du relevé :** état consigné ici. La publication attend Yves, comme l'article.

## Ce qui est écarté

**Le serveur MCP.** Pas de serveur : `ccraft` a déjà le contrat d'un outil de script — deux
commandes, une description en JSON sur la sortie standard, des codes de retour — et un agent qui a
un terminal s'en sert par le skill ([ADR 0027](adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)).
Un serveur n'apporterait rien que le skill ne porte déjà, pour une interface à tenir de plus.

**Le plugin Claude.** Aucun plugin capture-craft n'est installé, et rien ne le demande : le skill
atteint déjà les agents par le dépôt et par les archives. Une place de marché de plugins se poserait
sur les *releases* GitHub ; elle attendrait le miroir (A-26) plutôt que de devancer sa place.

## Le miroir GitHub (A-26)

Un dépôt GitHub en miroir, avec les *releases* — le lanceur d'ArtCraft lit des releases GitHub, pas
des dépôts GitLab. Il conditionne trois canaux : l'entrée au lanceur, la place d'un plugin, et des
*releases* lisibles par des outils que nous ne tenons pas. Yves a créé le dépôt et le jeton du pipeline
le 2026-12-25 : `main` et les étiquettes publiées y partent
([publier une version](publier-une-version.md#le-miroir-github-et-le-lanceur-dartcraft)). Sa première
*release* est la 1.1.0, au format du lanceur : la demande d'A-25 (ArtCraft) peut partir.

## Ce qui attend Yves

1. **La demande au lanceur d'ArtCraft** — son texte est prêt dans
   l'[analyse](analyse/artcraft.md#demande-sur-storytoldcraft-launcher) ; elle part de son compte GitHub.
2. **La publication LinkedIn** — la page à copier est prête ; son adresse rejoindra le site.
3. **La publication YouTube** — le kit est prêt ; d'abord vérifier si la vidéo est en ligne en
   *Non répertoriée*, puis la passer publique ou la programmer.

## Tenir ce plan

Ce document est une photographie du 2026-12-13. Quand un canal change d'état — un post qui sort,
un miroir qui naît, un canal qui s'use — la demande de fusion qui le change met ce plan à jour, et
l'issue du ticket en dit un mot : les canaux se relèvent, ils ne se supposent pas.