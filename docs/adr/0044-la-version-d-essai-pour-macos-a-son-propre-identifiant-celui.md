# ADR 0044 — La version d'essai pour macOS a son propre identifiant, celui de la version publiée ne change pas

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : l'identifiant et le nom de l'application dans son `Info.plist` —
  `scripts/assembler-app-macos.sh`, et ses deux appelants, `scripts/construire-sur-mac.sh`
  (l'essai) et `scripts/paquet-macos.sh` (la publication). Revoit l'identifiant fixé par
  l'ADR 0012 ; sa signature d'essai ne change pas.

## Contexte

L'ADR 0012 a donné à la version d'essai l'identifiant `com.yg-devworks.capture-craft`, à une
époque où aucune version publiée n'était installée sur le Mac. Depuis l'ADR 0015, la version
publiée porte le même identifiant, signé Developer ID et notarisé. Les deux vivent sur le
même Mac : la 0.10.0 dans `/Applications`, chaque essai dans `~/Downloads/capture-craft-<commit>`.

macOS garde l'autorisation « Enregistrement de l'écran » **par identifiant**, rattachée à
**une** exigence désignée. Relevé sur le Mac le 2026-12-01, en essayant #60, dans
`/Library/Application Support/com.apple.TCC/TCC.db` : une seule entrée
`kTCCServiceScreenCapture` pour `com.yg-devworks.capture-craft`, accordée, dont l'exigence
est celle de la 0.10.0 (`… anchor apple generic … certificate leaf[subject.OU] = P56474C46Z`).
L'essai, signé `identifier "com.yg-devworks.capture-craft" and certificate leaf = H"…"`, n'y
a pas droit, et l'y autoriser la retire à l'application installée. Les Réglages ne montrent
qu'une ligne « Capture-Craft » pour les deux. Le 2026-11-20 déjà, la même entrée avait dû être
remise à zéro (`tccutil reset ScreenCapture com.yg-devworks.capture-craft`).

Sans autorisation, ScreenCaptureKit rend une image grise sans erreur ; l'application le voit et
refuse de capturer (ADR 0010). La panne n'est donc pas silencieuse, mais chaque passage de
l'une à l'autre se paie par les Réglages et une relance — ce que l'ADR 0012 voulait fermer.

L'identifiant publié est, lui, un contrat : la mise à jour des installations ne remplace
l'application que par une version signée sous lui (`app/src/mise_a_jour/systeme.rs`,
`IDENTIFIANT`). Le changer couperait toutes les installations de leurs mises à jour.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Un identifiant propre à l'essai, `com.yg-devworks.capture-craft.essai`, et le nom « Capture-Craft essai » | Deux entrées dans les Réglages, chacune accordée une fois pour toutes ; on voit laquelle on autorise ; l'essai garde la signature de l'ADR 0012, qui marche par SSH | Une autorisation de plus à donner, une fois ; l'essai n'est plus tout à fait le paquet publié | **retenue** |
| Signer l'essai de l'identité Developer ID, comme la publication : la même exigence, une seule entrée valable pour les deux | L'essai est le paquet publié au bit près, et l'autorisation déjà donnée vaut pour lui ; `paquet-macos.sh --essai` sait déjà le faire, par le runner du Mac | Developer ID ne signe que dans la session graphique d'Yves (ADR 0012) : le runner échoue dès que l'écran est verrouillé (la 0.2.0 et la 0.9.1, en novembre) ; et chaque essai serait du code non relu signé publiquement au nom d'Yves | écartée : un essai ne doit dépendre ni d'une session ouverte, ni de la clé qui signe pour le public |
| Garder un seul identifiant, et remettre l'autorisation à zéro à chaque passage | Rien à changer | Les Réglages et une relance à chaque passage, dans un sens puis dans l'autre ; l'application qu'on quitte perd son autorisation sans qu'on le lui demande | écartée : c'est la panne constatée |

## Décision

La version d'essai porte l'identifiant `com.yg-devworks.capture-craft.essai` et le nom
« Capture-Craft essai » ; la version publiée garde `com.yg-devworks.capture-craft`, celui que
vérifie la mise à jour. `assembler-app-macos.sh` les tient tous les deux et prend le genre en
paramètre, `essai` ou `publication` ; le signataire de `construire-sur-mac.sh` refuse de signer
un identifiant qui n'est pas un identifiant d'essai.

## Conséquences

- **Ce que ça coûte** : l'essai demande l'autorisation une dernière fois, sous son nouveau
  nom. Les essais déjà déposés dans `~/Downloads` gardent l'ancien identifiant : autorisés,
  ils reprendraient l'entrée de l'application installée — ils se jettent. L'essai n'est plus le
  paquet publié à l'identique : ce qui dépendrait de l'identifiant (domaine de préférences,
  notifications, ouverture à la connexion) diffère entre les deux. Aujourd'hui rien n'en
  dépend : la configuration et la bibliothèque sont rangées sous `Capture-Craft`, pas sous
  l'identifiant, et restent partagées.
- **Ce que ça ne règle pas** : les deux ne tournent toujours pas en même temps — elles se
  disputeraient le raccourci de capture et l'icône de la barre des menus.
- **Ce que ça ferme** : un essai sous l'identifiant publié. `assembler-app-macos.sh` refuse un
  genre inconnu, le signataire refuse l'identifiant publié, et un test
  (`mise_a_jour::systeme::tests::la_version_d_essai_n_a_pas_l_identifiant_publie`) tient les
  deux identifiants : celui de la publication égal à `IDENTIFIANT`, celui de l'essai différent.
- **Ce qui la remettrait en cause** : un essai construit et signé comme la publication — par
  le runner, sous Developer ID — n'aurait plus besoin d'un identifiant à lui ; ou un macOS qui
  rattacherait l'autorisation à l'exigence désignée plutôt qu'à l'identifiant.
