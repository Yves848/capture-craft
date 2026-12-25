# ArtCraft — proposer Capture-Craft à la suite

- **Date :** 2026-11-19 (issue #13) ; mise à jour le 2026-11-20, après les versions 0.1.0 et
  0.2.0 et les décisions d'Yves.
- **Relevé :** le 2026-11-19, revu le 2026-11-20, sur les dépôts publics de l'organisation
  GitHub `storytold`, par leur API et leurs fichiers. Les chiffres et les états de demandes
  changent vite : ils valent pour ces jours-là.
- **Statut au 2026-12-24 :** le premier message est parti le 2026-11-20, du compte GitHub
  d'Yves ([plan de diffusion](../plan-de-diffusion.md)). L'interface en anglais est livrée
  ([ADR 0025](../adr/0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md)). La
  demande d'entrée au lanceur n'attend plus que la première *release* GitHub à son format (#25) :
  le dépôt et le jeton du pipeline sont là depuis le 2026-12-25, elle viendra au prochain tag.
- **Ce que le relevé ci-dessous ne dit plus :** la capture se fait aussi sous Linux, avec Hyprland
  ([ADR 0057](../adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)), et une
  démo courte sort en GIF ou en MP4 muet ([manuel](../demo-courte.md)) ; le montage vidéo reste hors
  du périmètre. Le brouillon de la demande au lanceur, plus bas, est à jour de la 1.0.2.

## En bref

1. **ArtCraft accueille des applications tierces**, sous l'étiquette « community app » de son
   lanceur. Deux y sont entrées : SolidCraft et MailCraft. C'est la voie à viser — pas l'entrée
   dans la suite officielle, qui supposerait de céder le dépôt.
2. **Personne n'impose une application** : l'ajout d'une application tierce est la décision
   d'un mainteneur, et d'un seul. Ce qu'on peut faire, c'est rendre le « oui » facile : une
   demande que des utilisateurs portent déjà, des versions publiées et vérifiables, une PR prête.
3. **Le nom est pris, et gardé.** Un projet `CaptureCraft` existe déjà sur GitHub, dans le même
   créneau, un mois plus tôt. Yves garde Capture-Craft (2026-11-20) ; chaque message signale
   l'homonyme d'emblée.
4. **Capture-Craft est à moitié recevable.** Fait : deux versions publiques, téléchargeables
   sans compte, la version macOS signée Developer ID et notarisée, l'interface en anglais (#26),
   et des paquets que le lanceur sait lire. Manque la première *release* GitHub, au prochain tag (#25).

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
| Interface | egui / eframe — le lanceur le dit, l'organisation entretient sa copie d'egui | egui / eframe ([ADR 0008](../adr/0008-l-interface-s-ecrit-avec-egui.md)) ; sous macOS, depuis l'issue #16 — après la 0.2.0 —, barres et alertes en contrôles AppKit, egui gardant le contenu ([ADR 0024](../adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md), proposé) |
| Licence | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` ([ADR 0003](../adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md)) |
| Systèmes | macOS, Windows, Linux | macOS, Windows ; Linux sans la capture |
| Esprit | local, sans compte, fichiers lisibles | local, sans compte, fichiers lisibles |

**La place est libre, et demandée.** Aucune application de la suite ne capture l'écran.
[artcraft#2148](https://github.com/storytold/artcraft/issues/2148), ouverte le 2026-10-11 par
un utilisateur, demande une application de capture et d'enregistrement d'écran ;
[wordcraft#3908](https://github.com/storytold/wordcraft/issues/3908) et
[filmcraft#943](https://github.com/storytold/filmcraft/issues/943) réclament la capture dans
WordCraft et dans FilmCraft.

**ScreenCraft occupe la moitié vidéo.** [ScreenCraft](https://github.com/MarshallNickolauson/ScreenCraft),
enregistreur et monteur d'écran en Rust, est proposé en réponse à #2148
([artcraft#2337](https://github.com/storytold/artcraft/issues/2337)). Capture-Craft refuse la
vidéo ([spécification](../specification.md)) : les deux se complètent, et le message doit le
dire d'emblée. Au 2026-11-20, ni #2148 ni #2337 n'ont bougé depuis le 2026-10-15.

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
mainteneur au 2026-11-20, et aucune application tierce n'est entrée depuis MailCraft. Le seul
mot d'un membre, sur NoteCraft, dit un critère : « We shouldn't have apps just for Windows ».
Une proposition de rendre le catalogue extensible par des données
([#989](https://github.com/storytold/craft-launcher/issues/989)) est ouverte, sans suite.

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
- **Des paquets par système** : MSI ou zip portable sous Windows, DMG sous macOS, AppImage ou
  `.tar.gz` sous Linux.
- **Une icône et ses licences**, une page de détails, et la description d'une ligne traduite dans
  tous les catalogues de langue du lanceur — le travail de qui écrit la PR.
- **Un agent n'approuve jamais une application tierce.** Le relecteur signale qui possède le
  dépôt, son âge, son historique, si les versions sont signées — et s'arrête là. Le reste est
  l'affaire d'un mainteneur.

### Ce qu'il lit, au fichier près

Lu dans son code le 2026-11-20 — `crates/core/src/platform.rs`, `release.rs`, `catalog.rs` —,
face à la release 0.2.0 de Capture-Craft :

| | Release 0.2.0 (GitLab) | Ce que le lanceur lit |
|---|---|---|
| Hôte | registre de paquets de GitLab | `https://github.com/<propriétaire>/<dépôt>/releases`, rien d'autre |
| Empreintes | `SHA256SUMS` | `SHA256SUMS.txt`, au nom exact |
| macOS | `capture-craft-0.2.0-macos-arm64.zip` | un `.dmg` seulement : `capture-craft-<ver>-macos-arm64.dmg`, signé de l'équipe épinglée (`mac_team`) |
| Windows | `capture-craft-0.2.0-windows-x86_64.zip`, un dossier dedans | `.msi`, ou `capture-craft-<ver>-windows-x64-portable.zip`, l'exécutable au premier niveau — `x86_64` n'est pas lu, c'est `x64` |
| Linux | `capture-craft-0.2.0-linux-x86_64.tar.gz`, un dossier dedans | `.AppImage`, ou un `.tar.gz` rangé en `bin/capture-craft`, `share/…` |

**La panne silencieuse :** un fichier dont le nom ne suit pas
`<app>-<version>-<os>-<arch>[-portable].<ext>` est écarté sans un mot (`parse_asset_name`
rend `None`), et le lanceur ne trouve simplement pas de paquet pour ce système. Aucun des trois
paquets de la 0.2.0 n'y serait lu. C'est l'objet de #25.

## Où en est Capture-Craft

Dans l'ordre où ça coûterait de le découvrir trop tard.

**1. Le nom — décidé : gardé.** [`TSA3000/capturecraft`](https://github.com/TSA3000/capturecraft)
s'appelle CaptureCraft — « outil libre de capture d'écran et d'annotation en Rust pur », dit
son README —, `MIT OR Apache-2.0`, écrans figés puis sélection, éditeur eframe, Windows, macOS
et Linux. Créé le 2026-10-16, versions publiées jusqu'à la v0.24.4 du 2026-10-20, rien depuis
au 2026-11-20 ; une étoile. Un second « captureCraft »,
[capturecraft.app](https://www.producthunt.com/products/capturecraft), outil d'habillage de
captures, a son organisation GitHub depuis janvier 2025. Précédent dans la suite : DiagramCraft
a dû devenir MisterDiagram, « un autre projet avait déjà le nom »
([artcraft#2336](https://github.com/storytold/artcraft/issues/2336)).

Yves garde Capture-Craft (2026-11-20) : deux versions, le site et l'identifiant macOS le
portent déjà. Le risque reste — un relecteur qui regarde l'âge et l'historique du dépôt voit un
homonyme plus ancien —, et la parade est de le nommer avant qu'on le découvre : chaque message
le signale. Dans le lanceur, l'identifiant serait `capture-craft`, celui des noms de paquets.

**2. Les binaires publics — faits sur GitLab, à refaire pour GitHub.** La 0.1.0 (2026-11-19)
et la 0.2.0 (2026-11-20) sont publiques, téléchargeables sans compte, avec leurs empreintes
([ADR 0015](../adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)).
Elles ont figé les versions 1 et 2 du format ; l'ADR 0017 dit comment il continue — un ajout
ouvre la version suivante. Reste ce
que lit le lanceur, [au fichier près](#ce-quil-lit-au-fichier-près) : une *release* GitHub — **#25**. Ses
trois paquets, DMG compris, sont prêts depuis le 2026-12-24
([ADR 0081](../adr/0081-le-lanceur-d-artcraft-recoit-ses-paquets-refaits-de-gitlab.md)).

**3. La signature macOS — faite.** La version publiée est signée Developer ID et notarisée par
le pipeline du tag (A-7). La demande au lanceur donnera l'identifiant d'équipe. Windows n'est
pas signé : le lanceur n'y vérifie que l'empreinte, et Windows avertit au premier lancement.

**4. La langue — faite.** L'interface parle anglais et français depuis #26. La suite parle anglais d'abord, avec des catalogues de
traduction partagés ([craft-i18n](https://github.com/storytold/craft-i18n)). Aucune règle
écrite n'y oblige une application tierce ; une interface que les relecteurs ne lisent pas ne
passera pas : c'est ce qui avait fait passer #26 avant la demande.

**5. La maturité.** La 1.0.2 (2026-12-23) capture sous macOS, Windows et Linux. Sous Linux, la
capture demande Hyprland : la demande le dit. Plusieurs pans attendent encore les essais d'Yves
sur son Mac et son PC (`AMELIORATIONS.md`). MailCraft est entré en bêta publique, v0.11 : le
numéro de version n'est pas un obstacle.

## Les décisions

Prises par Yves le 2026-11-20.

| | Décision | Ce qui en découle |
|---|---|---|
| **D1** | **Garder le nom** Capture-Craft | chaque message signale l'homonyme `TSA3000/capturecraft` |
| **D2** | **Un miroir GitHub**, GitLab restant la source ; les *releases* y suivent le format du lanceur | #25. Yves crée le dépôt GitHub et le jeton du pipeline, qu'il dépose lui-même au coffre |
| **D3** | **Developer ID et notarisation pour macOS** — A-7, déjà en place | rien de plus ; Windows peut attendre |
| **D4** | **L'anglais et le français**, par catalogues, **avant la demande au lanceur** | #26 |
| — | **Le premier contact dès le nom fixé**, sans attendre #25 ni #26 | le commentaire ci-dessous, à poster maintenant |

## La démarche

1. **Fait : le commentaire sur
   [artcraft#2148](https://github.com/storytold/artcraft/issues/2148)**, du compte GitHub
   d'Yves, le 2026-11-20.
2. **Fait : l'interface en anglais** (#26), et **les paquets au format du lanceur** (ADR 0081).
3. **Fait : le dépôt GitHub et son jeton** (#25), créés par Yves le 2026-12-25. Une première
   *release* y suit au prochain tag, que le lanceur doit lire avant la demande.
4. **La demande sur le lanceur**, comme celles de SolidCraft et MailCraft, en offrant la PR.
   Elle part du compte d'Yves : une session ne parle pas en son nom. Brouillon ci-dessous,
   `<OWNER>`, `<VERSION>` et `<TEAM_ID>` à remplir le jour de l'envoi.
5. **La PR**, calquée sur [#1360](https://github.com/storytold/craft-launcher/pull/1360) :
   ligne de catalogue, page de détails, icône et licences, description traduite, tests du
   catalogue. Si un membre la reprend, le laisser faire.

## Brouillons

En anglais, la langue des dépôts d'ArtCraft. Ils n'annoncent que ce que l'outil fait dans sa
version publiée : la 0.2.0 pour le premier, la 1.0.2 pour la demande.

### Commentaire sur artcraft#2148, envoyé le 2026-11-20

Gardé tel qu'il est parti, avec les faits de ce jour-là.

```markdown
For the screenshot half of this request: Capture-Craft is an open-source screenshot and
markup tool in Rust (egui), MIT OR Apache-2.0. Version 0.2.0 is out for macOS (Apple
silicon, signed and notarized) and Windows 11; on Linux the editor and the library run,
screen capture comes later.

A hotkey freezes the screens; you draw a region or pick a window, and the capture goes
straight into a local library that remembers where it came from (app, window, time) and can
be searched. A thumbnail lets you copy it, drag it into another app, or open the editor:
arrow, line, rectangle, ellipse, pencil, highlighter, text, numbered steps, masks (solid,
mosaic or pixelate), frames and a watermark. No account, no cloud: plain files in a folder,
and a command line, `ccraft`, that renders an annotated capture and reports what it wrote
as JSON.

It does still images only, so it sits next to ScreenCraft (#2337) rather than competing with
it. Not to be confused with TSA3000/capturecraft, an unrelated project with a similar name.

Code and releases: https://gitlab.yg-devworks.com/yves/capture-craft
Site: https://capture-craft.yg-devworks.com/en/

I'd like to see it in the ArtCraft Launcher as a community app, the way SolidCraft and
MailCraft are. The interface is in French for now: before asking there, I'm adding English
and a GitHub mirror whose releases follow the launcher's asset names. Then I'll open the
request on storytold/craft-launcher, and I can prepare the PR.
```

### Demande sur storytold/craft-launcher, après #25

Titre : `[feature request] Add Capture-Craft (screenshots and markup) as a community app`

`<OWNER>` est `Yves848`, `<VERSION>` la première release du miroir (#25), `<TEAM_ID>`
l'identifiant d'équipe de l'identité Developer ID.

```markdown
Capture-Craft is an open-source screenshot and markup tool in Rust, and the screenshot half
of storytold/artcraft#2148. (Not related to TSA3000/capturecraft, which shares the name.)

| | |
|---|---|
| Repository | https://github.com/<OWNER>/capture-craft |
| License | MIT OR Apache-2.0 |
| UI | egui / eframe, English and French |
| Platforms | macOS 14+ (Apple silicon), Windows 11 x64, Linux x86_64 (editor, library and CLI everywhere; screen capture under Hyprland) |
| Release assets | `capture-craft-<VERSION>-macos-arm64.dmg`, `…-windows-x64-portable.zip`, `…-linux-x86_64.tar.gz`, with `SHA256SUMS.txt` |
| macOS signing | Developer ID, app and DMG notarized (team <TEAM_ID>) |
| Windows signing | none; the launcher checks the SHA-256 |
| Bundle id | com.yg-devworks.capture-craft |

I can open the PR following #1360: catalog row, details page, icon with its license
texts, and the one-line description in every complete catalog. I understand adding a
third-party app is a maintainer's call.
```

### La fiche du catalogue

Les champs de `CraftApp` (`crates/core/src/catalog.rs`, relu le 2026-12-24), pour la PR. Les
autres restent à `None` ou vides.

| Champ | Valeur |
|---|---|
| `id` · `name` | `capture-craft` · `Capture-Craft` |
| `tagline` | `Screenshots and markup` |
| `color` · `ink_light` · `ink_dark` | le bleu de l'application, `0x1679f6`, et ses deux variantes lisibles |
| `repo` | `<OWNER>/capture-craft` |
| `kind` · `publisher` | `Community` · `yg-devworks` |
| `bundle` | `com.yg-devworks.capture-craft` |
| `site` | `https://capture-craft.yg-devworks.com/en/` |
| `mac_team` | `<TEAM_ID>`, que donne `codesign -dv` sur l'application publiée |

S'y ajoutent l'icône de 128 px, ses licences, et la ligne `tagline` traduite dans chaque catalogue
complet du lanceur.

## Ce que cette recherche n'a pas fait

- **La demande au lanceur n'est pas envoyée** : elle part du compte d'Yves, après #25.
- **Les registres de marques n'ont pas été consultés** pour « Capture-Craft » ; seuls GitHub et
  une recherche web l'ont été. Le nom étant gardé, c'est le seul contrôle qui reste à faire
  avant que le lanceur ne l'affiche.
- **La qualité du code de `TSA3000/capturecraft` n'a pas été jugée** : seuls son dépôt, ses
  versions et sa description ont été lus.
- **Le nom du fondateur** vient de la presse, pas d'une source d'ArtCraft.
- **Le format du lanceur a été relu dans son code, pas essayé avec lui** : aucune release GitHub
  n'existe encore. `scripts/lanceur/essais.py` applique ses règles à nos paquets.
