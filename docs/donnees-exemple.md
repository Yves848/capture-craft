# Données d’exemple

Depuis la version 1.0.0 · Issues #243 à #254.

Pour expliquer un échec d’envoi, tu veux montrer qui relance le transfert.
Un rectangle noir suffit dans un ticket d’assistance. Dans un tutoriel, deux
libellés permettent de distinguer le client du fournisseur. Dans une démo,
le lecteur retrouve les mêmes personnes avec des coordonnées fictives.

## Essayer sans capture réelle

1. Dans la **Bibliothèque**, laisse la sélection vide et ouvre **Données
   d’exemple** à droite du bouton de présentation ou dans **•••**.
2. Sur la première vue, compare **Original privé**, **Aplats** et
   **Exemples**. Léa Martin devient Camille Roy et Louis Martin devient
   Noé Vidal. Leurs courriels suivent. Passe à la deuxième vue. Les personnes
   ont échangé leurs places et gardent leurs identités d’exemple.
3. Reviens à la première vue. En mode **Exemples**, coche **J’ai vérifié
   cette vue et ses textes**. L’atelier avance à la prochaine vue à vérifier.
4. Dans la légende de la deuxième vue, examine la proposition sous le texte
   privé. Clique sur **Appliquer la correction**. Vérifie la vue.
5. À 2,8 s, clique sur la notification encadrée. **L. Martin** peut désigner
   deux personnes. Choisis **Associer à…** puis la bonne adresse ou **Garder
   masqué**. Vérifie cette dernière vue. **Valider la série** affiche le
   résultat sans les textes privés ni les cadres de correction.

## Partir de tes captures, d’un guide ou d’une démo

- Dans la bibliothèque, sélectionne des captures avec ⌘ sur Mac ou Ctrl sur
  PC. Ouvre l’atelier. L’ordre va de la plus ancienne à la plus récente.
  La limite est de 256 captures et de 256 Mio de pixels pour la série.
- Dans un guide ouvert qui contient des étapes,
  clique sur **Données d’exemple**. L’atelier reprend le titre, les légendes
  et le rendu des étapes dans leur ordre actuel. La copie finale est un
  nouveau brouillon. Tu retrouves le guide de départ en quittant l’atelier.
- Après une prise dans [Saisir l’instant](instant.md) ou un enregistrement
  de [Montrer en direct](montrer-en-direct.md), ouvre l’atelier au-dessus du
  film. L’analyse reprend chaque état conservé, y compris les réapparitions.
  Les protections de la démo et leurs déplacements repérés précèdent la lecture.
  Le film d’origine reste disponible tant que tu ne quittes pas sa séance.

## Choisir une règle

| Modèle | Personnes et courriels | Téléphones et adresses | Références et identifiants |
| --- | --- | --- | --- |
| Démo commerciale | Fictifs | Fictifs | Fictifs |
| Tutoriel | Libellés | Libellés | Fictifs |
| Assistance | Nom légendé et courriel masqué | Aplats | Référence légendée et identifiant masqué |

**Règles de remplacement** permet de choisir la règle par catégorie. Les
secrets, dont les jetons et les adresses IP, restent opaques. Enregistre
puis charge la grille dans une autre séance. Essaie aussi le fichier
[exemples.json](../essai/exemples.json) fourni avec la version testable.
Aucun texte original, choix de personne ou libellé saisi ne voyage avec la grille.

**Autres noms** renouvelle les exemples sur toutes les vues et dans les
textes. Dans **Correspondances de la série**, saisis un libellé commun,
par exemple « Fournisseur B » ou « Administrateur ». Un aplat reste
prioritaire. Vider le champ rétablit la règle. Les courriels d’exemple
emploient le domaine example.org. Les numéros suivent la plage fictive
+1 202 555 0100 à 0199, puis reçoivent une extension.

La lecture rapproche un prénom et un nom de la partie du courriel qui
précède @. Elle ignore la casse, les accents et les séparateurs dans ce
rapprochement. Une personne relevée quelque part dans la série se retrouve
aussi sous son identifiant, `lea.martin`, et avec le nom en premier,
« Martin, Léa ». Un prénom ou un nom isolé, une initiale ou un identifiant
abrégé comme `lmartin` ne suffisent pas : l’occurrence est signalée et reste
masquée jusqu’à ton choix. Une civilité n’est pas une initiale. « M. Martin »
ne devient jamais Marie Martin de lui-même. Deux adresses qui donnent le même
nom créent une ambiguïté. Vérifie les rapprochements, surtout lorsque plusieurs personnes
utilisent une boîte commune. Une adresse sans rapport avec le nom ou un
pseudonyme ne suffit pas pour déduire une identité. **Associer à…** permet
de rectifier l’occurrence. Dans un texte ambigu, la proposition prudente
est **[masqué]**. Tu peux aussi reformuler le texte.

## Contrôler les copies

La lecture utilise le moteur local du système ou Tesseract sous Linux.
Elle recherche des motifs, dont les formes belges usuelles : « Rue de la
Loi 16, 1000 Bruxelles », « 0475/12.34.56 », « Jan Van den Berghe ». Elle
peut rater le nom isolé d’une personne qui n’apparaît nulle part ailleurs, un
texte flou, des initiales sans points, un numéro de client ou de TVA, ou une
adresse inhabituelle. Les cadres de l’essai intégré sont
fournis pour que le scénario fonctionne même sans moteur. Sur tes images,
vérifie aussi les avatars, les codes QR, les barres de titre et les
notifications. Examine les petits caractères à **100 %**. Trace un
rectangle sur chaque oubli, sur chaque vue où il apparaît. Pour corriger
un rectangle manuel, clique dessus, retire-le et trace-le à nouveau.

La copie reçoit d’abord des zones opaques. Sur fond assez uniforme, le
rendu estime l’encre et la graisse, puis ajuste la taille de la police
intégrée à la place disponible. Le résultat peut différer de la police
d’origine. Un remplacement illisible ou trop long laisse la zone opaque.
Un bandeau de 32 pixels identifie les copies. Les images très étroites
sont élargies à 220 pixels pour garder le texte lisible.

**À corriger** parcourt les anomalies. Relis le titre, les légendes et les
noms de sortie. Changer les règles, les correspondances ou un texte impose
une nouvelle relecture de la série. Changer une zone exige de revérifier
la vue concernée. Le profil Confidentiel empêche l’ouverture de l’atelier.
Un changement de profil met fin à la séance.

## Sortir de l’aperçu final

- **Exporter les PNG…** crée un dossier neuf nommé **exemples**. Les images
  sont numérotées à partir de **exemple-001.png**. L’opération refuse de
  remplacer un dossier existant. Les contrôles et le filigrane du profil
  s’appliquent à l’enregistrement.
- **Créer un guide privé** conserve uniquement les bases aplaties, le titre
  protégé et les légendes corrigées dans une nouvelle procédure. Les anciennes
  annotations, les liens vers les sources et les noms de fichiers privés
  restent dans les originaux. Les ajouts ultérieurs relèvent des contrôles du guide.
- **Ouvrir dans Démo courte** reprend les images protégées et les instants
  d’une série enregistrée. Prépare et relis le [GIF ou MP4](demo-courte.md)
  avant de l’enregistrer. Reviens à **Données d’exemple** pour corriger une vue.
  L’atelier ne remplace rien à la volée pendant une présentation et ne lit
  pas de vidéo externe.

La fermeture efface la table de correspondances de la séance. Seules
les zones couvertes perdent leurs pixels d’origine dans les copies. Une
donnée que tu as laissée visible peut toujours être lue.
