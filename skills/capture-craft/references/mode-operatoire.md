# Un mode opératoire

Plusieurs captures, dans l'ordre du geste ; sur chacune, les étapes numérotées de ce qu'on y
fait ; à côté, un texte dont chaque point porte le numéro de sa pastille. La boucle est celle
de `SKILL.md` — `nouveau`, `reperer`, les annotations, la vérification, `rendre` —, une fois
par capture. Ce qui change, c'est ce qui doit tenir **d'une capture à l'autre**.

## Ce qui casse sans bruit

- **Un numéro d'image qui n'est pas celui du texte.** Le lecteur suit « 4. Valide » et la
  pastille 4 est sur un autre bouton. Rien ne le signale : c'est toi qui le tiens.
- **Une numérotation qui repart à 1** à chaque capture, alors que le texte compte de 1 à 9.
- **Une capture oubliée dans la revue des masques** : la troisième montre l'adresse que la
  première cachait.

## La marche

1. **L'ordre.** Range les captures dans l'ordre du geste, et donne-leur un nom qui le garde :
   `01-connexion.png`, `02-reglages.png`… Demande l'ordre s'il n'est pas évident.
2. **Le plan des étapes, avant de dessiner.** Une table : numéro, capture, élément visé, texte
   du point. Les numéros se suivent **d'une capture à l'autre** — la première porte 1 et 2, la
   deuxième 3, 4 et 5 — sauf si l'utilisateur veut repartir à 1 à chaque écran.
3. **Un réglage pour toute la série** : même `taille`, même `forme`, même `couleur` d'étape ;
   même cadre, s'il y en a un. Des captures de densités différentes — un écran Retina et un
   écran ordinaire — n'ont pas la même largeur pour le même contenu : garde alors le rapport
   `taille / largeur de l'image` constant, pour que les pastilles paraissent égales une fois
   les images affichées à la même largeur.
4. **Chaque capture** : `nouveau`, `reperer`, puis les pastilles. Pose-les **à côté** de
   l'élément, pas dessus — en haut à gauche de lui, par exemple —, ou relie-les par une
   flèche courte quand la place manque. Un encadré autour d'un champ à remplir aide.
5. **La revue des masques, capture par capture**, comme le dit `SKILL.md` : chacune est
   partagée, chacune se vérifie.
6. **Deux écrans en une image**, quand le lecteur doit les voir ensemble — un menu et la
   fenêtre qu'il ouvre : `ccraft accoler` pose la pièce contre le côté nommé de la capture,
   annotations et masques compris, et écrit un nouveau document avec sa propre image
   d'origine. Rien des fichiers donnés n'est remplacé. Revois l'assemblage par `reperer`
   comme une capture : une annotation qui débordait d'une image paraît maintenant sur
   l'autre. Si `ccraft` avertit d'une autre densité, la pièce paraîtra plus grande ou plus
   petite : accole des captures du même écran.

   ```sh
   ccraft accoler travail/01-connexion.json --piece travail/02-reglages.json --cote droite --sortie travail/01-02.json
   ccraft reperer travail/01-02.json --sortie travail/vue-01-02.png
   ```

7. **`rendre`** chaque document dans un dossier `images/`, à côté du texte.
8. **Le texte.** Un Markdown dont la liste suit la table du point 2 :

   ```markdown
   ## Créer un jeton d'accès

   ![Écran de connexion](images/01-connexion.png)

   1. Saisis ton identifiant.
   2. Clique sur **Continuer**.

   ![Réglages du compte](images/02-reglages.png)

   3. Ouvre **Jetons d'accès**.
   ```

   La liste Markdown numérote d'elle-même : écris les vrais numéros, et vérifie qu'un point
   placé après une image ne repart pas à 1 — selon le moteur qui l'affiche, il faut alors
   écrire `3.` explicitement, ce que fait l'exemple.

9. **Le contrôle final** : relis chaque image rendue avec la table. Chaque numéro y paraît
   une fois, sur le bon élément, et dans l'ordre du texte. Rends à l'utilisateur le texte,
   le dossier `images/`, et la liste de ce qui a été masqué, capture par capture.
