# 0074 — Un pixel défilant garde sa position et sa prise

La [capture défilante](../defilement.md) attend une réponse stable et un
recouvrement unique. Un raccord est une translation selon un axe. Les vues
peuvent revenir sur une zone, y compris au croisement de plusieurs prises.
Chaque pixel garde le rang de sa première acquisition. Une contradiction
interrompt l’ajout avant toute modification des tuiles. Annuler retire
uniquement les pixels de la prise annulée.

L’assemblage, l’aperçu réduit, les extraits et la lecture partagent les mêmes
coordonnées. La sortie complète exige une couverture sans trou. La pagination
prend ses bandes dans le rendu protégé. Les pages du PDF ne contiennent ni
calque, ni texte privé, ni source attachée. L’automatisation exige un
destinataire natif vérifiable. Sous Hyprland le défilement reste manuel.
