# ADR 0084 — Le titre traduit appartient au guide, et ne ferme pas l'export

- **Date** : 2026-12-30
- **Statut** : proposé
- **Portée** : le format `capture-craft/guide`, qui passe en version 4 pour les guides au titre
  traduit (#307). Complète l'[ADR 0083](0083-une-langue-montre-sa-propre-capture-dans-l-etape-du-guide.md).

## Contexte

La traduction portait sur les étapes seules. Un guide exporté en allemand gardait son titre
français. L'issue demande que le titre se traduise comme le reste, et qu'un titre manquant soit
signalé sans empêcher la sortie.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| `titres.<code>` dans le guide, avec son accord | Un seul titre par langue, périmé quand l'original change | Une version 4 du format | **retenue** |
| Le titre dans la traduction d'une étape | Aucun champ au niveau du guide | Il suit la première étape : déplacer ou retirer celle-ci le perd | écartée |
| Un texte sans accord | Plus simple | Un titre d'origine retouché sortirait avec l'ancienne traduction, sans un mot | écartée |

## Décision

**Le titre traduit est un champ du guide, validé comme une traduction d'étape.** Son accord porte
sur la langue, le titre d'origine et la traduction.

**Il ne ferme pas l'export**, à la différence d'une étape. Sans accord valable, le titre d'origine
sert, et l'application comme `ccraft` nomment la langue.

**La version 4 ne s'écrit que pour un guide au titre traduit.** L'empreinte d'approbation ne
compte les titres que s'il y en a : un guide validé par une version antérieure le reste.

## Conséquences

- Une application plus ancienne refuse un guide au titre traduit, en entier.
- Ajouter ou retoucher un titre traduit demande de valider de nouveau la révision, comme un texte
  d'étape.
- Le nom du dossier exporté reste `guide-<code>`.
