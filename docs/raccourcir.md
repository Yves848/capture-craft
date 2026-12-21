# Raccourcir une capture

Dans l’éditeur, ouvre le menu des sorties ou cherche **Raccourcir** avec
**⌘ K** ou **Ctrl K**. Dans la bibliothèque, sélectionne une ou plusieurs
captures et choisis **Raccourcir** au clic droit. L’atelier travaille en local
sur l’image recadrée, sans le cadre décoratif. Enregistre d’abord les
modifications de la capture si tu souhaites rouvrir tes extraits plus tard.

## Retirer des bandes ou garder des passages

1. Choisis **Retirer**, puis **Lignes** ou **Colonnes**. Glisse sur l’image
   entre deux limites. Recommence autant que nécessaire sur les deux axes.
   La partie hachurée disparaîtra. **Garder** inverse la sélection sur chaque
   axe utilisé. Un axe sans sélection reste entier. Avec deux axes, seuls les
   croisements des intervalles conservés subsistent.
2. Déplace un bord par sa poignée. **Alt** suspend l’accrochage au contenu.
   Pour saisir des pixels, double-clique sur les valeurs. Sur la source,
   y 80–110 désigne les lignes 80 à 109 du recadrage. Une bande vide ou une
   suppression totale est refusée. Les intervalles se recouvrant sont réunis.
3. Vérifie **Résultat**, puis reviens à **Source** pour continuer. Les images
   à 100 % et à 200 % se parcourent par les barres de défilement. Les
   annotations suivent les pixels. Celles qui traversent la coupe peuvent être
   tronquées ou disparaître. Vérifie les flèches et les textes signalés.
4. Si une loupe réaffiche un détail qui disparaîtrait, l’atelier bloque le
   résultat. **Conserver les cibles** ajoute des bandes protégées. Modifie-les
   sous **À préserver**. Si la cible est hors du recadrage, modifie le
   recadrage dans l’éditeur ou choisis **Retirer les loupes** pour cet extrait.
   Les masques restent opaques, y compris les mosaïques.

Dans **Style**, **Présentation** propose un joint invisible, droit, ondulé,
déchiré, pointillé ou légendé. **Documentation** propose un raccord visible,
légendé par défaut. **Preuve** impose une marque pour chaque omission, même
en bordure, avec les limites dans l’image d’origine. La liste des coordonnées
reste lisible dans le projet privé même quand la place manque sur l’image.
Ce mode indique les modifications. Il ne certifie pas l’authenticité d’une capture.

## Choisir les suggestions

- **Espaces et répétitions** travaille sur les couleurs de l’image, même sans
  reconnaissance de texte. Les grandes marges et les répétitions exactes
  peuvent aussi contenir des informations utiles. Coche les propositions
  voulues puis choisis **Appliquer la sélection**.
- **Reconnaître le texte** utilise le moteur local. Les mots reconnus servent
  aussi à placer les bords entre les lignes ou les colonnes. Dans **Journal**,
  règle le nombre de lignes avant et après chaque erreur ou avertissement.
  Les passages voisins se rejoignent. Le passage au mode Garder remplace
  les bandes du mode Retirer, et inversement.
- **Tableau** propose de protéger la première ligne, les totaux et la première
  colonne estimée. Vérifie la largeur et les en-têtes sur plusieurs lignes.
  Les protections ont priorité sur les coupes. Utilise **Annuler** si le
  résultat ne convient pas. Aucune suggestion n’est appliquée automatiquement.

## Projets, variantes et nouvelles captures

Nomme l’extrait dans le champ sous la liste et quitte le champ. **Dupliquer**
permet de produire une variante. **Projet → Enregistrer le projet** crée un
fichier privé pour la capture active avec ses 64 extraits au maximum et ses
50 dernières modifications. **Annuler** et **Rétablir** fonctionnent après
réouverture. Garde la capture, le document et son PNG ensemble. Pour rouvrir,
pars de la même capture et choisis **Projet → Ouvrir un projet**. Un original
modifié ou un projet d’une autre capture est refusé. Utilise un nouveau nom
pour chaque enregistrement.

Crée un modèle depuis un extrait puis ouvre la nouvelle capture. Choisis
**Projet → Appliquer un modèle**. Pour une série, sélectionne au préalable
les prises dans la bibliothèque ou ajoute-les par **Nouvelle capture**.
**Tester sur la série** essaie l’extrait actif sur chaque prise. L’atelier
cherche une correspondance unique autour des limites, à 96 pixels au plus.
Un changement d’échelle, de thème, un blanc uniforme ou des répétitions
peuvent empêcher le recalage. Dans ce cas, choisis **Corriger à la main** et
redessine les bandes. Sur chaque prise, ouvre **Résultat** et valide l’extrait.
Une correction ultérieure de la découpe exige une nouvelle validation.

**Copier** et **Exporter le PNG** livrent l’extrait actif. **Envoyer au Studio**
enregistre d’abord son PNG puis ouvre le Studio. **Guide de tous les extraits**
crée un dossier guide-extraits, avec une étape Markdown par extrait de la prise
active. **Exporter la série** produit l’extrait actif de chaque prise.
Les projets, modèles, originaux, textes reconnus et noms d’extraits restent
privés. Les PNG contiennent uniquement les pixels aplatis et, si elle existe,
la densité. L’atelier est indisponible en mode confidentiel. Le profil actif
peut imposer des contrôles supplémentaires ou un filigrane.

## Vérifier et exporter avec ccraft

Choisis le document JSON de la capture ou un PNG autonome. Un original
associé à un document ne doit jamais servir à contourner les protections.
La commande lit des fichiers explicites, sans accès à la session de l’éditeur,
à son profil ou à ses filigranes. Ne l’utilise pas sur une capture confidentielle.
Elle ne fait aucune reconnaissance de texte. Le dossier de sortie doit exister.

```sh
ccraft raccourcir verifier essai/capture.json --projet essai/extraits.json
ccraft raccourcir exporter essai/capture.json --projet essai/extraits.json --extrait Preuve --sortie sorties
ccraft raccourcir verifier essai/capture.json --modele essai/modele-extrait.json
```

Avec un projet, l’absence de `--extrait` choisit l’extrait actif. Avec un
modèle, donne une à 256 sources dans l’ordre souhaité. Examine les résultats
dans l’atelier. Après accord, passe le champ `confirmation` du bilan de
vérification à `--confirmer` avec les mêmes fichiers et le même ordre.

```sh
ccraft raccourcir exporter essai/capture.json --modele essai/modele-extrait.json --confirmer EMPREINTE --sortie sorties
```

Le bilan JSON `capture-craft/lot-extraits` version 1 donne le numéro de chaque
source, son état, les dimensions produites et le nombre d’omissions, de masques
et d’annotations touchés. Le code 0 signifie `pret` ou `ecrit`, le code 2
une erreur de syntaxe. Le code 1 indique un refus. Pour `source`, rouvre
l’original vérifié. Pour `reperes`, ajuste la découpe dans l’atelier. Pour
`loupe`, conserve sa cible ou retire la loupe. Pour `a_revoir`, reprends la
validation. Pour `vide`, vérifie qu’il y a une omission et des pixels conservés.
Pour `destination`, choisis un dossier sans fichiers en conflit. Pour `format`
ou `limite`, vérifie le projet, les noms et la taille du lot. Les fichiers
`extrait-001.png`, `extrait-002.png` et suivants sont créés sans écrasement.
