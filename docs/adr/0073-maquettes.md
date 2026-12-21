# 0073 — Une proposition graphique reste distincte de l’observation

La [maquette](../maquettes.md) est un fichier privé autonome qui référence
le document et l’image par leurs empreintes. L’éditeur ne peut donc pas
enregistrer la retouche à la place de l’observation. Les opérations portent
sur une vue protégée et le rendu réapplique annotations et masques.

Les images du ticket sont aplaties et identifiées dans leurs pixels. On
peut ainsi les lire séparément. Toute sortie est locale. Une recapture ou
un changement de protection ouvre une nouvelle décision de l’auteur.
L’application ne crée aucun ticket et ne modifie aucun statut GitLab.
