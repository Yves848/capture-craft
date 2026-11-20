# ArtCraft — proposer Capture-Craft à la suite

- **Date :** 2026-11-19 (issue #13)
- **Relevé :** le 2026-11-19, sur les dépôts publics de l'organisation GitHub `storytold`, par
  leur API et leurs fichiers. Les chiffres et les états de demandes changent vite : ils valent
  pour ce jour-là.
- **Statut :** recherche faite, **aucun contact pris**. Rien n'a été publié hors de ce dépôt.
  Quatre décisions reviennent à Yves avant tout message : voir [ce qu'il reste à
  décider](#ce-quil-reste-à-décider).

## En bref

1. **ArtCraft accueille des applications tierces**, sous l'étiquette « community app » de son
   lanceur. Deux y sont entrées : SolidCraft et MailCraft. C'est la voie à viser — pas l'entrée
   dans la suite officielle, qui supposerait de céder le dépôt.
2. **Personne n'impose une application** : l'ajout d'une application tierce est la décision
   d'un mainteneur, et d'un seul. Ce qu'on peut faire, c'est rendre le « oui » facile : une
   demande que des utilisateurs portent déjà, des versions publiées et vérifiables, une PR prête.
3. **Le nom est pris.** Un projet `CaptureCraft` existe déjà sur GitHub : même créneau
   — capture et annotation —, même langage, même licence, créé un mois avant Capture-Craft, avec
   des versions publiées. Proposer sous ce nom, c'est passer pour la copie.
4. **Capture-Craft n'est pas encore recevable** : pas de binaire public, pas de dépôt GitHub,
   une interface en français seulement, et une chaîne de capture qu'Yves n'a pas encore essayée
   sur son Mac ni sur son PC.

## La suite ArtCraft

Une suite d'applications de création libres, écrites en Rust, lancée en octobre 2026 : PhotoCraft,
VectorCraft, FilmCraft, LightCraft, PdfCraft, WordCraft, GridCraft, DeckCraft, CADCraft,
SoundCraft, FigCraft et une dizaine d'autres
([Korben](https://korben.info/crafting-apps-artcraft.html),
[Techaeris](https://techaeris.com/2026/10/07/artcraft-launches-7-open-source-creative/)). Elle
s'installe par un lanceur, [ArtCraft Launcher](https://github.com/storytold/craft-launcher).
Ses librairies partagées, et ce qu'elles vaudraient pour construire Capture-Craft, ont leur
propre analyse : [les librairies d'ArtCraft](artcraft-librairies.md) (issue #24).

Ce qui rapproche Capture-Craft de la suite :

| | ArtCraft | Capture-Craft |
|---|---|---|
| Langage | Rust seulement | Rust seulement |
| Interface | egui / eframe — le lanceur le dit, l'organisation entretient sa copie d'egui | egui / eframe ([ADR 0008](../adr/0008-l-interface-s-ecrit-avec-egui.md)) |
| Licence | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` ([ADR 0003](../adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md)) |
| Systèmes | macOS, Windows, Linux | macOS, Windows ; Linux sans la capture |
| Esprit | local, sans compte, fichiers lisibles | local, sans compte, fichiers lisibles |

**La place est libre, et demandée.** Aucune application de la suite ne capture l'écran.
[artcraft#2148](https://github.com/storytold/artcraft/issues/2148), ouverte le 2026-10-11, demande
une application de capture et d'enregistrement d'écran ;
[wordcraft#3908](https://github.com/storytold/wordcraft/issues/3908) et
[filmcraft#943](https://github.com/storytold/filmcraft/issues/943) réclament la capture dans
WordCraft et dans FilmCraft.

**ScreenCraft occupe la moitié vidéo.** [ScreenCraft](https://github.com/MarshallNickolauson/ScreenCraft),
enregistreur et monteur d'écran en Rust, est proposé en réponse à #2148
([artcraft#2337](https://github.com/storytold/artcraft/issues/2337)). Capture-Craft refuse la
vidéo ([spécification](../specification.md)) : les deux se complètent, et le message doit le
dire d'emblée.

## Le contact

ArtCraft décide **en public**. Il n'y a pas de personne à qui écrire en privé pour obtenir
une entrée : la décision se prend et se motive sur GitHub.

| Qui | Rôle | Où |
|---|---|---|
| Les *owners* — administrateurs de l'organisation `storytold` | Tranchent une objection, approuvent les applications tierces. La presse nomme Brandon Thomas fondateur ; pas vérifié à la source | GitHub |
| Les mainteneurs — l'équipe `craft-app-team` | Relisent et fusionnent ; seuls à pouvoir accepter une application tierce dans le lanceur | GitHub |
| La communauté | Porte les demandes d'application | [Discord](https://discord.gg/artcraft), issues GitHub |

Canaux publics de l'organisation : [getartcraft.com](https://getartcraft.com),
[Discord](https://discord.gg/artcraft), [X](https://x.com/get_artcraft),
[LinkedIn](https://www.linkedin.com/company/artcraft-ai). Aucune adresse de courriel publiée sur
l'organisation GitHub.

Les règles de décision sont dans [craft-contrib](https://github.com/storytold/craft-contrib) :
[RFC-0000](https://github.com/storytold/craft-contrib/blob/main/rfcs/0000-decision-process.md).

## Trois voies, une seule praticable

| Voie | Ce qu'elle demande | Verdict |
|---|---|---|
| **Application communautaire du lanceur** | Une ligne au catalogue du lanceur, par PR sur `storytold/craft-launcher`, acceptée par un mainteneur. Le dépôt reste à son auteur. Précédents : SolidCraft, MailCraft | **à viser** |
| Application officielle de la suite | Une RFC dans `craft-contrib`, sept jours de commentaires — l'ajout d'une application est une « grosse décision » —, puis le dépôt sous `storytold` et ses règles : CI commune, règles de la maison, interface d'abord en anglais, et **aucune mention d'un agent dans une PR** (règle 15 du tronc commun) | écartée : c'est céder le projet, et ses règles heurtent la façon dont ce dépôt est mené |
| Incubateur `artcraft-candidates` | Une organisation ouverte par un membre de la communauté ([artcraft#2336](https://github.com/storytold/artcraft/issues/2336)), sans réponse des mainteneurs ; des auteurs dont il copiait le dépôt lui ont demandé de tenir ces copies à jour ou de les retirer | écartée : ne mène nulle part |

### Ce que montrent les deux entrées réussies

| Application | La demande | La PR | Accord |
|---|---|---|---|
| SolidCraft | une demande d'utilisateur, [craft-launcher#172](https://github.com/storytold/craft-launcher/issues/172), le 2026-10-11 | [craft-launcher#963](https://github.com/storytold/craft-launcher/pull/963), écrite par un membre | 2026-10-28 |
| MailCraft | une demande d'utilisateur, [craft-launcher#295](https://github.com/storytold/craft-launcher/issues/295) | [craft-launcher#1360](https://github.com/storytold/craft-launcher/pull/1360), écrite par un membre | 2026-11-08, fusion le 2026-11-10 |

**Les PR venues de l'extérieur de l'équipe attendent.** NoteCraft
([#979](https://github.com/storytold/craft-launcher/pull/979), depuis le 2026-10-29), DrawCraft
([#1326](https://github.com/storytold/craft-launcher/pull/1326)), AccountingCraft
([#1442](https://github.com/storytold/craft-launcher/pull/1442)), LiteCADViewer
([#624](https://github.com/storytold/craft-launcher/pull/624)) : aucune n'a l'accord d'un
mainteneur au 2026-11-19. Le seul mot d'un membre, sur NoteCraft, dit un critère : « We
shouldn't have apps just for Windows ». Une proposition de rendre le catalogue extensible par
des données ([#989](https://github.com/storytold/craft-launcher/issues/989)) est ouverte, sans
suite.

Ma lecture : ce qui a fait entrer SolidCraft et MailCraft, c'est une demande d'utilisateurs qu'un
membre a reprise — pas une PR venue de l'extérieur. Envoyer d'abord une PR, c'est rejoindre la file.

### Ce que le lanceur exige d'une application tierce

D'après ses [consignes](https://github.com/storytold/craft-launcher/blob/main/AGENTS.md) et la
PR de MailCraft :

- **Les téléchargements viennent seulement des *releases* GitHub** du dépôt de l'application,
  épinglé au catalogue. Pas d'autre hôte.
- **Chaque *release* porte un `SHA256SUMS.txt`**, contre lequel tout fichier est vérifié.
- **Sous macOS, l'installation exige la signature Developer ID** de l'équipe de l'application.
  Sans elle, le lanceur n'installe rien sur un Mac : il ouvre une copie déjà présente, c'est tout
  — le sort de MailCraft aujourd'hui.
- **Des paquets par système** : MSI sous Windows, DMG sous macOS, `.deb`, `.rpm` ou AppImage sous
  Linux.
- **Une icône et ses licences**, une page de détails, et la description d'une ligne traduite dans
  tous les catalogues de langue du lanceur — le travail de qui écrit la PR.
- **Un agent n'approuve jamais une application tierce.** Le relecteur signale qui possède le
  dépôt, son âge, son historique, si les versions sont signées — et s'arrête là. Le reste est
  l'affaire d'un mainteneur.

## Ce qui manque à Capture-Craft

Dans l'ordre où ça coûterait de le découvrir trop tard.

**1. Le nom — la panne silencieuse.** [`TSA3000/capturecraft`](https://github.com/TSA3000/capturecraft)
s'appelle CaptureCraft — « outil libre de capture d'écran et d'annotation en Rust pur », dit
son README —,
`MIT OR Apache-2.0`, écrans figés puis sélection, éditeur eframe, Windows, macOS et Linux. Créé
le 2026-10-16, versions publiées jusqu'à la v0.24.4 du 2026-10-20, rien depuis. Un relecteur
d'ArtCraft regarde l'âge et l'historique du dépôt : face à un homonyme plus ancien qui promet la
même chose, Capture-Craft passerait pour la copie. Un second
« captureCraft », [capturecraft.app](https://www.producthunt.com/products/capturecraft), outil
d'habillage de captures, a son organisation GitHub depuis janvier 2025. Précédent dans la suite :
DiagramCraft a dû devenir MisterDiagram, « un autre projet avait déjà le nom »
([artcraft#2336](https://github.com/storytold/artcraft/issues/2336)). Plus le changement est
tardif, plus il coûte : l'identifiant macOS, dont dépend l'autorisation d'enregistrer l'écran
([ADR 0012](../adr/0012-les-versions-de-developpement-pour-macos-se-signent-d-une-id.md)), le
dossier de la bibliothèque ([ADR 0011](../adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)),
les noms des exécutables.

**2. Aucun binaire public.** Les versions testables sont réservées aux membres du projet
(`AGENTS.md`), et le dépôt vit sur une forge personnelle. Le lanceur ne télécharge que depuis
GitHub. Il faudrait un miroir GitHub et des *releases* publiques. Conséquence qu'on ne voit pas
venir : **le premier exécutable distribué fige la version 1 du format**
([ADR 0007](../adr/0007-la-version-1-du-format-reste-ouverte.md)) — tout type d'annotation ajouté
ensuite change la version. Mieux vaut que la bulle, l'étape numérotée et le rognage soient entrés
avant (A-11).

**3. La signature macOS.** macOS est le premier système de Capture-Craft. Sans Developer ID ni
notarisation, le lanceur ne l'y installera pas. C'est la décision A-7, et l'adhésion au programme
développeur d'Apple est payante.

**4. La langue.** L'interface est en français, chaînes écrites en dur. La suite parle anglais
d'abord, avec des catalogues de traduction partagés
([craft-i18n](https://github.com/storytold/craft-i18n)). Aucune règle écrite n'y oblige une
application tierce ; ma lecture est qu'une interface que les relecteurs ne lisent pas ne passera
pas.

**5. La maturité.** La capture, le raccourci, le glisser-déposer et la corbeille n'ont jamais
tourné devant Yves, ni sous macOS ni sous Windows (A-15, A-17, A-19). Sous Linux, la capture
n'existe pas encore — et un membre d'ArtCraft a déjà objecté à une application limitée à un
système. MailCraft est entré en bêta publique, v0.11.

## Ce qu'il reste à décider

Toutes reviennent à Yves. Ma recommandation suit chacune.

| | Décision | Recommandation |
|---|---|---|
| **D1** | Garder le nom, ou en changer avant tout contact | **En changer**, avant le premier binaire public : ensuite, chaque changement fait perdre une autorisation macOS et casse un chemin. Le vérifier sur GitHub, chez ArtCraft, et dans les registres de marques que la suite consulte pour nommer ses fonctions ([règles de nommage](https://github.com/storytold/craft-contrib/blob/main/standards/naming.md)) |
| **D2** | Distribuer publiquement, depuis GitHub | **Oui, par un miroir** : la forge personnelle reste la source, GitHub reçoit le code et les *releases* avec `SHA256SUMS.txt`. Remplace la règle « artefacts réservés aux membres » d'`AGENTS.md` pour les versions publiées, pas pour les versions d'essai |
| **D3** | Signer (A-7) | **Developer ID et notarisation pour macOS** : sans elles, pas d'installation par le lanceur sur le premier système de l'outil. Windows peut attendre — le lanceur n'y vérifie que l'empreinte, Windows avertira seulement |
| **D4** | L'interface en anglais | **Anglais et français**, par catalogues, avant le premier contact. C'est aussi ce qui ouvre l'outil à d'autres qu'Yves |

## La démarche, une fois D1 à D4 tranchées

1. **Les essais d'Yves** sur le Mac et le PC, et les corrections qu'ils demandent.
2. **Une première *release* publique**, signée, sur GitHub.
3. **Le premier contact, en public** : un commentaire sur
   [artcraft#2148](https://github.com/storytold/artcraft/issues/2148), qui présente l'outil comme
   la moitié « image fixe » de la demande, et un mot sur le [Discord](https://discord.gg/artcraft).
   Brouillon ci-dessous.
4. **Une demande sur le lanceur**, comme celles de SolidCraft et MailCraft, en offrant la PR.
   Brouillon ci-dessous.
5. **La PR**, calquée sur [#1360](https://github.com/storytold/craft-launcher/pull/1360) :
   ligne de catalogue, page de détails, icône et licences, description traduite, tests du
   catalogue. Si un membre la reprend, le laisser faire.

## Brouillons

En anglais, la langue des dépôts d'ArtCraft. `<NAME>` et `<REPO>` attendent D1 et D2, les
autres champs entre chevrons la première *release* signée. Ils n'annoncent que ce que l'outil
fait au 2026-11-19 — pas la bulle, l'étape numérotée, l'image épinglée ni le texte reconnu, qui
ne sont pas faits ; les compléter le jour de l'envoi.

### Commentaire sur artcraft#2148

```markdown
For the screenshot half of this request: I'm building <NAME>, an open-source screenshot
tool in Rust (egui), MIT OR Apache-2.0, for macOS and Windows, with Linux next.

A hotkey freezes the screens; you pick an area or a window, and the capture goes straight
into a local library that remembers where it came from (app, window, date) and can be
searched. A thumbnail lets you copy it, drag it into another app, or open the editor:
arrows, lines, shapes, pen, highlighter, text, and redaction. No account, no cloud: plain
files in a folder, and a command line that renders an annotated capture and prints what it
wrote.

It does still images only, so it sits next to ScreenCraft (#2337) rather than competing
with it.

Code: <REPO> · Releases: <REPO>/releases

If it's useful, I'd be glad to see it in the ArtCraft Launcher as a community app, the way
SolidCraft and MailCraft are, and I can prepare the PR.
```

### Demande sur storytold/craft-launcher

Titre : `[feature request] Add <NAME> (screenshots and markup) as a community app`

```markdown
<NAME> is an open-source screenshot and markup tool in Rust, and the screenshot half of
storytold/artcraft#2148.

| | |
|---|---|
| Repository | <REPO> |
| License | MIT OR Apache-2.0 |
| UI | egui / eframe |
| Platforms | macOS (Apple silicon), Windows x64; Linux: <STATE> |
| Release assets | DMG, MSI<, AppImage>, with SHA256SUMS.txt |
| macOS signing | Developer ID, notarized (team <TEAM_ID>) |
| Bundle id | <BUNDLE_ID> |

I can open the PR following #1360: catalog row, details page, icon with its license
texts, and the one-line description in every complete catalog. I understand adding a
third-party app is a maintainer's call.
```

## Ce que cette recherche n'a pas fait

- **Aucun message envoyé**, ni sur GitHub ni sur Discord : ce serait parler au nom d'Yves, sous
  un nom qui reste à décider.
- **Les registres de marques n'ont pas été consultés** pour « Capture-Craft » ; seuls GitHub et
  une recherche web l'ont été.
- **La qualité du code de `TSA3000/capturecraft` n'a pas été jugée** : seuls son dépôt, ses
  versions et sa description ont été lus.
- **Le nom du fondateur** vient de la presse, pas d'une source d'ArtCraft.
