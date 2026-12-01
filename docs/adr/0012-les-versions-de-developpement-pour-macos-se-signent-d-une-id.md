# ADR 0012 — Les versions de développement pour macOS se signent d'une identité stable

- **Date** : 2026-11-19
- **Statut** : proposé, revu en partie par ADR 0044 (l'identifiant de l'essai)
- **Portée** : la version testable macOS — `scripts/construire-sur-mac.sh` : identifiant de
  l'application, identité de signature, et ce qu'elles laissent sur le Mac. Pas une version
  distribuée, qui se signera autrement.

## Contexte

macOS rattache l'autorisation d'enregistrer l'écran à l'**exigence désignée** de
l'application signée. Jusqu'ici, `scripts/construire-sur-mac.sh` signait « ad hoc »
(`codesign --sign -`) : l'exigence désignée est alors l'empreinte du binaire. Chaque
version testable est donc, pour macOS, une application nouvelle — l'autorisation donnée à la
précédente ne vaut plus pour elle (« Autorisation perdue à chaque recompilation »,
proposition, sources). Sans autorisation, ScreenCaptureKit rend le fond d'écran ou une
image grise sans erreur. L'application le détecte et refuse de capturer (ADR 0010), mais
chaque version d'essai commencerait par un passage dans les Réglages et une relance :
l'issue #8 range cette panne parmi celles à trancher dans la tranche.

Mesuré sur le Mac d'Yves le 2026-11-19, par SSH — c'est ainsi que le script construit :

- le trousseau de session porte deux identités de signature d'Apple, de développement et
  Developer ID. **Ni l'une ni l'autre ne signe par SSH** : `codesign` répond
  `errSecInternalComponent`, la clé privée d'un trousseau de session ne s'ouvrant pas hors
  de la session graphique ;
- une identité auto-signée (certificat X.509 « signature de code »), importée dans un
  trousseau à part qu'on déverrouille par son mot de passe, **signe par SSH**, et donne
  l'exigence `identifier "…" and certificate leaf = H"…"` : elle ne dépend plus du binaire,
  seulement de l'identifiant et du certificat.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Une identité auto-signée, créée une fois sur le Mac dans un trousseau à part, et un identifiant d'application fixe | L'exigence désignée ne change plus d'une version à l'autre : l'autorisation survit ; rien à acheter ni à confier | Le mot de passe du trousseau est posé à côté de lui ; une identité que personne d'autre ne reconnaît | **retenue** |
| L'identité Developer ID d'Yves | L'exigence s'ancre chez Apple et l'équipe ; la voie d'une version distribuée et notariée | Par SSH, elle exige de déverrouiller le trousseau de session — le mot de passe de session d'Yves dans un script —, ou d'ouvrir à `codesign` l'accès à la clé qui signe publiquement en son nom | écartée pour les versions d'essai ; reste celle d'une version distribuée |
| Garder la signature ad hoc, et réaccorder l'autorisation à chaque version | Rien à mettre en place | Chaque essai commence par les Réglages et une relance ; les entrées périmées s'accumulent dans la liste | écartée : c'est la panne que l'issue #8 demande de fermer |

La deuxième option était la plus tentante : l'identité existe déjà, et c'est celle qu'il
faudra pour distribuer. Elle a été écartée parce que la faire marcher par SSH demande de
confier à un script soit un secret d'Yves, soit la clé qui signe en son nom pour le public —
un prix sans rapport avec une version d'essai, que personne ne télécharge.

## Décision

La version testable macOS a l'identifiant fixe `com.yg-devworks.capture-craft`, et se signe
de l'identité auto-signée « Capture-Craft essai », que `construire-sur-mac.sh` crée
au premier passage dans un trousseau à part,
`~/Library/Application Support/capture-craft/signature/`, sans l'ajouter aux trousseaux que
le système consulte. Le script refuse de déposer une version dont l'exigence désignée ne
repose pas sur ce certificat.

## Conséquences

- **Ce que ça coûte** : le mot de passe du trousseau vit à côté de lui, lisible du seul
  compte d'Yves. Un programme qui tourne déjà sous ce compte peut signer avec cette
  identité, et hériter de l'autorisation accordée à Capture-Craft. C'est accepté pour une
  machine d'essai : il faut déjà exécuter du code sous le compte d'Yves pour s'en servir.
- **L'identifiant change une fois** : `app.capture-craft.editeur`, celui de l'éditeur seul,
  désignait un domaine qu'Yves ne possède pas, et l'application n'est plus seulement un
  éditeur. Aucune autorisation n'avait été donnée sous l'ancien nom — l'application ne
  capturait pas : c'est le seul moment où le changer ne coûte rien.
- **Ce que ça ferme** : changer l'identifiant ou recréer l'identité fait perdre
  l'autorisation une fois de plus. Supprimer le dossier `signature/` revient à recréer
  l'identité.
- **Gatekeeper n'en sait rien** : la version d'essai n'est pas téléchargée, donc pas mise en
  quarantaine, et s'ouvre ; une version distribuée devra être signée Developer ID et
  notariée.
- **Ce qui la remettrait en cause** : que macOS cesse d'accepter une identité auto-signée
  pour rattacher l'autorisation — le premier essai d'Yves sur une **deuxième** version le
  dira : l'autorisation doit y être déjà accordée.
