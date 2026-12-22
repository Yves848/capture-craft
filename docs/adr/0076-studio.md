# 0076 — Une composition privée lie des rendus protégés et leurs versions

Les habillages de présentation ne changent ni les cadres historiques ni les
documents. Le [Studio](../studio.md) porte un autre format, version 1. Le
cœur dessine la même composition pour l’éditeur et la ligne de commande.
L’adaptateur partagé de fichiers vérifie les sources et la destination.

Un agrandissement lit la même vue protégée que son parent. Si elle a changé,
l’ancien aperçu n’est plus réutilisable. Le rendu substitue un aplat opaque
à la pixelisation avant tout agrandissement. La validation porte sur une
langue, une page et un format. La commande ne valide rien. Le reçu de
chaque visuel permet de vérifier un fichier existant sans le recalculer.
Le modèle ôte les contenus, les liaisons et l’historique.
