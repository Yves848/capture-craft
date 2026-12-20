# 0071 — Conserver les révisions d’un guide dans l’espace privé

## Décision proposée pour essai

L’[ADR 0051](0051-un-mode-operatoire-s-exporte-en-un-dossier-markdown-ses-lege.md) définit l’export ponctuel. Cette décision le complète.
L’auteur peut conserver à sa demande une révision modifiable dans le dossier privé
des guides. Chaque révision possède ses propres originaux, documents et rendus, même
si cette copie coûte davantage d’espace disque. Déplacer une capture, retoucher un
document ou retirer une étape ne modifie aucune révision déjà écrite.

Les contrôles et les approbations sont liés au contenu. Une étape porte un identifiant
stable. Modifier une consigne invalide la validation de cette étape. Modifier l’image ou
les annotations impose de revoir les masques. L’approbation du guide dépend également de
l’ordre, du titre et de la révision. L’application et la CLI utilisent les mêmes règles.

La bibliothèque propose un rattachement après un déplacement ambigu. La CLI travaille
avec les associations enregistrées et se limite à vérifier ou régénérer. Elle n’approuve
rien. Les [fichiers du guide](../guides.md) restent locaux. Seul le dossier de lecture
contenant le README et les PNG protégés est destiné aux lecteurs.
