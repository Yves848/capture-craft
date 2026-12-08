# ADR 0054 — Sans certificat payant, chaque version déclare ses exécutables Windows non signés

- **Date** : 2026-12-08
- **Statut** : proposé
- **Portée** : la signature des exécutables Windows au tag, et ce que prépare chaque version —
  `distribution/windows-sans-signature`, `docs/publier-une-version.md`, l'entrée A-7
  d'`AMELIORATIONS.md`. Amende l'[ADR 0047](0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md) :
  le certificat IV de SSL.com n'est pas pris. Garde le mécanisme de
  l'[ADR 0052](0052-une-version-peut-partir-sans-signature-windows-si-elle-le-de.md).

## Contexte

L'ADR 0047 fait signer `capture-craft.exe` et `ccraft.exe` par le pipeline du tag, d'un
certificat de validation individuelle acheté chez SSL.com, la clé dans eSigner : un achat, une
validation d'identité, un abonnement compté en signatures. L'ADR 0052 laisse une version partir
sans signature si elle le déclare pour elle seule, en attendant ce certificat. La 0.11.0 est
partie ainsi le 2026-12-01.

Le 2026-12-08, la 0.12.0 est prête sur main (#73, configuration en version 8). Rien de la
signature n'existe : le projet n'a aucune variable CI/CD, et
`scripts/signature-windows-racine.pem` n'est pas sur main. Yves refuse d'acheter le certificat :
« Je refuse de payer. Il faut builder l'application sans certificat. » L'attente que supposait
l'ADR 0052 n'a plus de fin.

Ce que coûte un exécutable non signé est connu. Windows avertit au premier lancement d'un
fichier téléchargé, et le `LISEZMOI.txt` comme le site disent comment passer outre. Un poste
géré qui retire « Exécuter quand même » le refuse : c'est ce qui a bloqué la 0.9.0 en novembre
(issue #58).

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Renouveler la déclaration de l'ADR 0052 à chaque version** | Aucun code ne change. Un oubli fait échouer `preparer-version` dès la demande de fusion de la version, pas au tag. Le chemin de la signature reste rejoué par chaque demande de fusion, d'un certificat jetable, prêt pour le jour où un certificat viendrait | Une ligne à changer dans chaque demande de fusion de version | **retenue** |
| Une déclaration permanente : le fichier ne nomme plus de version | Plus aucun geste par version | Il faut changer `preparer-version` et ses gardes pour gagner une ligne par version, et la déclaration ne se relirait plus jamais | écartée |
| Retirer la signature du pipeline | Moins de code à faire vivre | Le chemin cesse d'être rejoué, et il cassera en silence avant la première version signée. C'est la raison pour laquelle l'ADR 0052 l'avait déjà écartée | écartée |
| Un certificat auto-signé | Gratuit, et l'exécutable porte une signature | Windows ne connaît pas l'émetteur : l'avertissement reste le même. Rien n'atteste l'éditeur que la signature affiche | écartée |
| SignPath Foundation, gratuite pour les projets libres | Une signature sans rien payer. La licence du dépôt, MIT OR Apache-2.0, est libre | L'éditeur affiché serait SignPath Foundation, pas Yves Godart. La construction doit passer par une intégration continue qu'elle reconnaît, et rien de ce qu'elle publie ne dit qu'une GitLab auto-hébergée en fait partie. Il faut aussi une candidature, des rôles, et une mention dans chaque release | pas examinée plus loin |
| Un certificat payant : SSL.com (ADR 0047), ou Artifact Signing de Microsoft | Une signature au nom d'Yves | Un achat, puis un abonnement | écartée par Yves |

## Décision

Capture-Craft ne prend pas de certificat payant pour Windows : chaque version publiée part avec
des exécutables Windows non signés, et la demande de fusion qui la prépare le déclare en
renouvelant `distribution/windows-sans-signature` pour elle (ADR 0052). La signature du pipeline
reste en place, et chaque demande de fusion la rejoue d'un certificat jetable.

## Conséquences

- **Ce que ça coûte** : à chaque version, Windows avertit au premier lancement de l'archive
  téléchargée. Un poste géré qui interdit de passer outre refuse Capture-Craft, sans recours
  pour l'utilisateur. Aucune réputation SmartScreen ne s'accumule au nom d'un éditeur.
- **Le geste de chaque version** : la demande de fusion qui change `Cargo.toml` change aussi la
  version de `distribution/windows-sans-signature`. Oubliée, elle fait échouer `preparer-version`
  dans son propre pipeline, avant tout tag.
- **Ce que ça ferme** : la vérification de l'éditeur Authenticode par la mise à jour, que
  l'ADR 0047 envisageait dans ses suites, n'a pas d'éditeur à vérifier. Les étapes « Signer
  sous Windows » de `docs/publier-une-version.md` ne servent plus que si cette décision tombe.
- **Ce qui la remettrait en cause** : un poste où Capture-Craft doit tourner et qui refuse les
  exécutables non signés. Ou une signature gratuite qu'acceptent la forge et Yves. Retirer le
  fichier suffit alors à revenir à l'ADR 0047.

## Suites

- Si la question revient : vérifier auprès de SignPath Foundation si une GitLab auto-hébergée
  peut porter la construction, et si Yves accepte que l'éditeur affiché soit la fondation.
