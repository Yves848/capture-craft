# Vérifier les issues 90 à 159

La version d’essai vient de la révision `abfa765`. Les fichiers factices et le [parcours de prise en main](../essai/NOTES-PAR-VERSION.md) accompagnent les exécutables. Utiliser une bibliothèque de test séparée. Le contrôle automatique ne vaut ni validation sur un poste physique ni autorisation de publier.

## Où essayer chaque changement

| Issues | Point de départ | Ce qu’il faut observer |
| --- | --- | --- |
| 90–92 | [Barre et profils](adr/0068-profils-et-barre-adaptative.md) | La barre reste accessible dans les zones étroites. J et Maj + J changent les outils et leurs styles sans effacer les annotations. |
| 93–96 | [Vérifier avant partage](adr/0069-controle-du-partage.md) | Comparer les destinations. Un risque bloquant doit empêcher aussi le glisser. Contrôler que le profil Confidentiel ne range aucune prise. |
| 97–101 | [Comparaison](comparaison.md) | Rejouer une référence, distinguer les zones strictes et ignorées, contrôler le code de sortie de `ccraft comparer`. |
| 102–107 | [Révisions des guides](guides.md) | Reprendre une capture, préserver une correction Markdown, refuser une régénération sans revue des masques. |
| 108–114 | [Procédure et lecteur](guides.md) | Limiter la prise à une fenêtre autorisée. Suspendre, corriger une étape, suivre une branche, vérifier le refus d’une cible modifiée. |
| 115–121 | [Illustrations](adr/0072-illustrations.md) | Contrôler les formes proposées, changer de langue et inspecter le SVG autonome pour vérifier que les pixels écartés ne sont pas inclus. |
| 122–128 | [Maquettes](maquettes.md) | Produire le ticket Observé / Proposé. Réouvrir la variante et vérifier une correction sur une nouvelle capture. |
| 129–135 | [Défilement](defilement.md) | Conserver les lignes figées une seule fois, suspendre un mauvais raccord, reprendre et contrôler les pages du PDF. |
| 136–142 | [Mesures](mesures.md) | Étalonner une distance, écarter un masque du prélèvement, rejouer les règles et consulter les schémas du rapport. |
| 143–150 | [Studio](studio.md) | Vérifier les six rendus du projet bilingue, changer une variante et réexporter les seules sorties modifiées. |
| 151–159 | [Bibliothèque](bibliotheque.md) | Retrouver la sélection après l’aperçu, reconstruire l’index, tester un plan périmé et vérifier qu’un usage bloque le nettoyage. |

## Contrôles effectués

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | ---: | ---: |
| Linux x86-64 | 470 réussis | 624 réussis, 1 ignoré |
| macOS sur Apple Silicon | 470 réussis | 598 réussis, 2 ignorés |
| Exécutables Windows x86-64 sous Wine | 469 réussis | 588 réussis, 1 échec, 1 ignoré |

Les suites dépendent de la cible. Sous Wine, le test `apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter` exige une installation de Segoe UI. Ce préfixe Wine n’en dispose pas. Le rendu de secours utilise Inter. Le [test de volume de la bibliothèque](mesures-bibliotheque.md) s’exécute séparément des suites ordinaires. L’autre test ignoré sur le Mac concerne la mise à jour par le réseau.

Les trois exécutables de `ccraft` ont produit les mêmes octets pour 17 sorties. L’essai couvre le PNG aplati, le SVG de l’illustration, les deux images du ticket, trois schémas de contrôle, six visuels Studio et quatre rapports JSON de bibliothèque. Le classement a d’abord été simulé sans écriture, puis appliqué au seul identifiant choisi.

Sur des bureaux d’essai isolés, l’éditeur Linux en français et l’éditeur Windows sous Wine en anglais ont ouvert la même bibliothèque fictive à 100 %, 150 % et 200 %. Dans chaque cas, le passage de la grille à la liste, l’aperçu avec Espace, la flèche droite et le retour avec Échap ont conservé les masques et la sélection. Les vues de la bibliothèque mesuraient respectivement 1 080 × 720, 1 620 × 1 080 et 2 160 × 1 440 pixels.

## Contrôles sur machine

- Sur le PC Windows, vérifier la police native, les permissions de capture, le raccourci global, la sélection entre écrans de densités différentes, le presse-papiers, le glisser et la corbeille. Les essais sous Wine ne reproduisent pas ces services Windows.
- Sur le Mac, essayer les autorisations d’enregistrement de l’écran et d’accessibilité avec l’application signée pour l’essai. Refuser, autoriser puis interrompre la prise pendant une interaction.
- Sur Linux avec Hyprland, contrôler l’identité de la fenêtre visée et la présence d’une fenêtre superposée. Le défilement et l’indication du geste y restent manuels. Les vues Linux vérifiées sous Xvfb emploient des captures fictives.
- Sur chaque système, contrôler la reprise après interruption, les masques et les fichiers écrits avant de tester des données réelles. Ne jamais vider la corbeille pour cet essai.

Les contrôles locaux se lancent avec `sh scripts/verifier.sh`. Le job GitLab `version-testable` reste à vérifier dans une demande de fusion.
