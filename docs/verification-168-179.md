# Vérifier les issues 168 à 179

La version testable vient de la révision `72132a9`. Le [parcours de prise en main](../essai/NOTES-PAR-VERSION.md)
utilise deux commandes fictives. Le [guide d’extraction](extraction.md) décrit
les règles, les sorties et les limites de la reconnaissance.

## Ce qu’on peut essayer

| Issue | Geste et résultat attendu |
| --- | --- |
| 168 | Dans Actions, chercher « extraire ». Cliquer sur un mot puis faire glisser la sélection sur plusieurs lignes. Vérifier la copie et le raccourci T sur l’écran figé. |
| 169 | Dans Tableau, comparer les colonnes aux pixels. Réunir deux cellules, les séparer, écarter une ligne puis annuler. |
| 170 | Choisir une case signalée. Comparer le détail agrandi à la proposition. Garder la lecture ou la corriger. |
| 171 | Comparer le code aux retraits d’origine. Choisir le langage et copier le bloc Markdown. |
| 172 | Dans Journaux, retrouver une erreur et sa suite dans la colonne du message. |
| 173 | Dans Données, vérifier le cadre de la valeur et la copier sans ouvrir l’adresse. |
| 174 | Réunir deux passages de captures différentes et inverser leur ordre. Les extraits d’une capture modifiée doivent disparaître à la relecture. |
| 175 | Charger le [modèle fourni](../essai/extraction.json), le dupliquer, changer une règle et enregistrer dans un nouveau fichier. Vérifier que seules les règles y figurent. |
| 176 | Tester le modèle sur les deux commandes. Le bandeau décale le total de la deuxième. Retrouver 1 210 et 605 dans la même colonne. |
| 177 | Sélectionner des captures dans la bibliothèque. Suspendre, reprendre puis relire les changements. Ajouter une copie et vérifier le signalement du doublon. |
| 178 | Corriger une décimale, vérifier le total, puis annuler. Une ligne sans aucun résultat et un champ obligatoire masqué empêchent la sortie. |
| 179 | Prévisualiser le lot, copier les cellules et les exporter dans un nouveau fichier. Comparer avec la simulation de `ccraft`. |

## Contrôles effectués

`sh scripts/verifier.sh` a réussi. Le contrôle comprend les types sur Windows
MSVC et macOS ARM64. Les suites diffèrent selon la plateforme.

| Environnement | Cœur et ligne de commande | Éditeur |
| --- | ---: | ---: |
| Linux x86-64 | 497 réussis | 641 réussis, 1 ignoré |
| macOS sur Apple Silicon | 497 réussis | 616 réussis, 2 ignorés |
| Exécutables Windows x86-64 sous Wine | 496 réussis | 605 réussis, 1 échec, 1 ignoré |

Sous Wine, le test existant `apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`
échoue. Le préfixe employé ne contient pas Segoe UI. Tous les tests de l’atelier
ont réussi. Les tests qui demandent les données françaises de Tesseract
ne font la lecture réelle que si ces données sont installées.

Sur le Mac, Vision a lu les numéros des deux commandes protégées sans
récupérer le nom du client. L’application d’essai est signée. La signature
et les empreintes des deux exécutables ont été vérifiées. La commande
autonome y signale l’absence de Tesseract.

Les trois exécutables de `ccraft` ont donné les mêmes octets pour les
[17 sorties de référence](verification-90-159.md). L’aide de l’extraction
et les rapports de six commandes refusées sont également identiques. Les
contrôles portent sur un PNG associé à un document, un export refusé, un
modèle d’un autre format, une sortie inconnue, une destination absente et
des options incompatibles. Les empreintes des exécutables et l’intégrité
de l’archive locale ont été vérifiées.

## Deux lots de 50 captures sous Linux

Les fichiers de ce contrôle sont des exemples synthétiques. Le premier lot
reprend les deux mises en page fournies et alterne la présence d’un bandeau.
Chaque commande porte un identifiant unique de 48201 à 48250. Tesseract 5.5.5
a lu les rendus protégés en français. Après réouverture du classeur, la
comparaison des 150 cellules aux valeurs attendues a vérifié les identifiants
en texte, les dates et les montants numériques. Aucun nom de client, lien
actif ou formule n’a été trouvé. Un deuxième lot en mode Texte a donné 275
lignes, identiques en développement et en version optimisée.

Sur les deux commandes embarquées, la simulation puis l’export ont été
essayés en TXT, TSV, CSV, XLSX, JSON et Markdown. Les rapports n’exposent
aucune des valeurs recherchées. Un autre essai a fourni au lecteur TSV
quatre chaînes commençant par des caractères de formule et un mot placé
sur un masque. Dans les sorties CSV et TSV, les quatre chaînes ont été
neutralisées. Dans le classeur, elles restent du texte. Le mot positionné
sur le masque est absent des trois fichiers.

## Un montant peut être faux et rester un nombre valide

Seize autres captures associent des libellés français ou anglais, un fond
clair ou sombre, quatre échelles de 100 à 200 % et deux positions du montant.
Tous les totaux valent 1 210. Le modèle accepte les deux langues de libellés.

Avec les données françaises de Tesseract, le contrôle du type seul détectait
un montant illisible. Sur deux fonds sombres, le moteur a aussi lu 17 410
au lieu de 1 210. Les scores étaient respectivement de 82 et 77 sur 100.

L’atelier et la commande demandent désormais une relecture des mots contenant
des chiffres sous le seuil de 85 dans Tableau et Modèle. Sur les seize
captures, cinq cellules de quatre commandes ont été signalées. Les trois
montants erronés ont été arrêtés avant écriture. Deux identifiants exacts
ont aussi demandé confirmation. Le score de Vision porte sur la ligne.
Windows.Media.Ocr ne fournit pas cette mesure.

Les douze lignes sans alerte sont exactes. La relecture des quatre autres
captures avec les données anglaises a rendu les quatre lignes attendues.
Ce changement de langue a été demandé explicitement pour l’essai.

## Essais dans la fenêtre

Sur Linux en français à 100 %, l’essai a ouvert les deux documents et
le modèle par les dialogues de fichiers. Le détail agrandi du montant a
permis une correction de 605,00 en 605,50 puis une annulation. Le contenu
tabulé récupéré du presse-papiers porte les deux montants initiaux dans
l’ordre des captures. Le clic sur un mot a aussi permis de copier le
numéro seul. Avec le profil Confidentiel actif, la commande de la palette
n’a pas ouvert l’atelier.

Sur la variante sombre de la commande 39206, l’éditeur a signalé 17 410
et montré 1 210 dans l’agrandissement. La correction à 1 210 a débloqué
la copie. L’annulation a rétabli l’alerte et le blocage. La comparaison
des pixels avant correction et après annulation donne zéro différence.

En anglais à 150 %, l’essai a ouvert la vue Journaux dans une fenêtre
réduite sous Linux. Sur le même réglage de densité, l’éditeur Windows
sous Wine signale l’indisponibilité de la reconnaissance et désactive la
sortie. Après Échap, la comparaison avec la vue initiale donne zéro
pixel modifié. La lecture effective par Windows.Media.Ocr reste à vérifier.

## Pourquoi le moteur relit les pixels

L’[index de recherche](adr/0048-le-texte-lu-dans-une-capture-se-garde-dans-un-fichier-a-cote.md)
peut contenir des mots masqués depuis sa création. L’atelier et la commande
partent du même rendu protégé que le [Studio](adr/0076-studio.md), recadré
et sans cadre décoratif. Une mosaïque y devient un aplat. Tout mot dont le
rectangle touche un masque est écarté. Lors de la sortie, l’empreinte de
chaque source est comparée à celle de la lecture.

La configuration et le document gardent leurs versions. Un modèle est un
fichier indépendant en version 1. Il a besoin de noms et de repères saisis
par la personne qui le crée. Relire ces textes avant de le partager.

## Limites à garder en tête

La reconnaissance dépend du moteur, de la police, de la résolution et des
langues installées. Une alerte attire l’attention sur un doute. Une absence
d’alerte ne garantit pas qu’un texte est exact. Les essais sur des images
synthétiques ne mesurent pas la fiabilité sur des captures réelles.

- La reprise, les corrections et les extraits restent en mémoire tant que
  l’atelier est ouvert. Seules les règles sont enregistrées dans le modèle.
- La fusion des cellules est horizontale. Les occurrences des champs répétés
  sont associées par rang. Vérifier les lignes incomplètes.
- Sur Windows natif, essayer la reconnaissance avec Windows.Media.Ocr et
  vérifier les langues et la police du système. Wine ne valide pas ce moteur.
- Les commandes autonomes utilisent Tesseract sur les trois systèmes. Le
  profil de l’application ne s’applique pas à une commande indépendante.
  Utiliser les documents annotés pour conserver les masques et le recadrage.
