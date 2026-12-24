# Faire relire une capture

Depuis la version 1.0.0 · Issues #255 à #266.

Trois fichiers ont des destinataires différents. Conserve le **dossier privé**
JSON. Donne le **lecteur** HTML aux personnes qui doivent commenter. Elles
te renvoient un **retour** JSON. Aucun fichier ne part automatiquement.
Un fichier local peut être recopié. L’auteur indiqué est un pseudonyme libre.

## Préparer les vues

Depuis le menu de **Copier** dans l’éditeur ou la palette d’actions,
choisis **Faire relire**. Dans la bibliothèque, utilise le clic droit sur
la sélection ou le menu **•••**. Sans sélection, l’exemple de réservation
s’ouvre. Dans un guide, le bouton reprend l’ordre et les légendes des
étapes. Dans **Retoucher une copie**, valide une variante. **Faire relire**
rassemble les variantes approuvées dont l’accord correspond au rendu.

Le dossier fige des images. Les documents passent par le rendu protégé du
Studio, avec le recadrage, les annotations et les masques renforcés en aplats,
sans le cadre décoratif. Pour un PNG autonome, tout ce qui est visible sortira.
Utilise au besoin **Données d’exemple** avant de commencer. Les légendes et
les titres saisis peuvent contenir un secret même si les images sont sûres.

1. Dans **Préparer**, saisis le titre et le nom de chaque vue. Corrige les
   légendes. Les flèches changent l’ordre tant qu’il n’y a aucun retour.
   **Ajouter une vue** accepte un document ou une image. **Retirer la vue**
   laisse le fichier de départ intact.
2. Choisis **Enregistrer le dossier privé** et donne un nom neuf à la copie.
   Conserve celle qui correspond à chaque envoi. Pour reprendre une autre
   séance, choisis **Ouvrir un dossier privé**.
3. Dans **Vérifier et partager**, regarde chaque rendu à 100 % et lis ses
   textes. Le repérage de données dans les libellés est indicatif. Si une
   donnée doit disparaître, corrige d’abord l’image dans l’éditeur.
4. Par défaut le lecteur exclut les avis. **Inclure les discussions ouvertes**
   reprend les fils encore rattachés, leurs réponses et la dernière demande
   de précision éventuelle. Coche **J’ai vérifié cette image** pour chaque
   vue et choisis **Créer le lecteur**. Donne un nom neutre au fichier
   HTML. Transmets-le par ton canal habituel.

Le profil Confidentiel empêche l’écriture. Un changement de profil pendant
la séance bloque les sorties. Le filigrane de l’enregistrement est appliqué
à l’entrée dans le dossier. Pour reprendre un dossier, retrouve la même
configuration de filigrane. Une règle de partage peut refuser la diffusion.

## Déposer un avis dans le navigateur

Ouvre la page dans un navigateur local avec JavaScript activé. Autorise le
téléchargement du fichier de retour. Aucun compte ni serveur requis. La page
ne dépend d’aucune police ou bibliothèque distante. Les flèches gauche et
droite changent de vue, + et − règlent le zoom, 0 ajuste l’image. Quand
l’image agrandie dépasse son cadre, les quatre flèches la parcourent et la vue
ne change plus. Appuie sur 0 pour revenir au passage d’une vue à l’autre.

Indique un nom ou un pseudonyme, choisis **Vue entière**, **Point** ou
**Rectangle** puis, si nécessaire, clique ou dessine sur l’image. Choisis
une suggestion, une question, un problème ou un blocage. Écris ton avis
puis clique sur **Ajouter**. Sélectionne un repère ou le fil associé pour
répondre. **Nouveau** commence un autre fil. **Annuler** efface le brouillon.

**Télécharger mes retours** produit un JSON contenant les nouveaux messages,
leurs auteurs, leurs positions et la révision. **Reprendre un retour** permet
de poursuivre avec la même page et le JSON précédent. Les avis saisis dans
la page restent en mémoire jusqu’au téléchargement. Relis leur contenu, puis
renvoie le JSON. Il ne contient pas les images.

## Réunir les réponses et décider

Dans le dossier privé correspondant à la page, ouvre **Retours**, puis
**Importer un retour** pour chaque personne. Un deuxième import du même
message ajoute zéro message. Deux avis identiques de personnes différentes
restent distincts. Un identifiant réutilisé avec un autre contenu, une zone
hors image, une réponse orpheline ou une autre révision font refuser le
fichier entier. Rouvre la copie envoyée pour consulter un retour ancien.

Filtre par auteur, priorité, état, dernière décision ou vue. **F6** avance,
**Maj + F6** recule. **Accepter** signifie que tu retiens la demande. Elle
reste ouverte. **Refuser** demande un motif. **Reporter**, **Rouvrir** et
**Demander une précision** conservent les décisions antérieures. Pour
répondre, ouvre **Répondre**, indique un nom et un texte. Pour un nouvel
échange, crée un autre lecteur avec les discussions souhaitées. Une nouvelle
réponse reçue sur un point clos le rouvre.

## Contrôler une correction

Sélectionne la vue et choisis **Charger une correction**. Une nouvelle
version remet ses points à vérifier, même après validation. Le haut montre
la vue commentée et le bas la version actuelle. Pour une zone, lance
**Rechercher la zone**. Le texte lu localement et le voisinage des pixels
peuvent suggérer plusieurs positions. Aucune suggestion ne confirme à elle
seule une correction. Vérifie le contexte autour des boutons homonymes.

Choisis une proposition ou désigne la cible par un clic ou un rectangle.
**Rattacher la zone** garde cette position. Un avis sur la vue entière
n’exige pas de repère. Choisis **Valider la correction** après examen.
En cas de doute, garde le point ouvert. Une image ne prouve ni le comportement
au clavier ni les droits réels du compte. Sauve le nouveau dossier privé.

Dans **Vérifier et partager**, relis toutes les discussions et les motifs.
**Compte rendu** crée un sous-dossier neuf nommé `relecture` dans le dossier
choisi. Le fichier `README.md` donne les points ouverts, les avis, les
décisions et les positions en pixels. Les PNG numérotés montrent la dernière
version de chaque vue. Les anciennes images restent dans le dossier privé.
Un nom précédé d’une arobase dans un avis s’affiche mais ne prévient personne
quand tu colles le compte rendu dans GitLab ou GitHub.

## Commandes

```sh
ccraft relecture preparer essai/capture.json essai/recette/reference.png --sortie prive.json
ccraft relecture verifier prive.json
ccraft relecture lecteur prive.json --confirmer VISA --sortie relecture.html
ccraft relecture importer essai/relecture.json essai/retour.json --sortie traite.json
ccraft relecture verifier traite.json
ccraft relecture lecteur traite.json --confirmer NOUVEAU_VISA --sortie echange.html --discussions --anglais
ccraft relecture rapport traite.json --confirmer NOUVEAU_VISA --sortie bilan
```

Le premier exemple crée un dossier indépendant. Le retour fourni vise
exclusivement `essai/relecture.json`. Le mode `importer` accepte plusieurs
retours dans la même commande. Aucun fichier existant n’est remplacé.
`verifier` donne les nombres de vues, remarques et points ouverts, la
révision et une empreinte `confirmation` du contenu privé. Remplace le
visa par cette valeur après relecture humaine du dossier. Une empreinte
ne prouve ni l’identité ni l’accord d’une personne. Le lecteur et le rapport
acceptent `--anglais`. Seul le lecteur accepte `--discussions`. L’éditeur
gère l’arbitrage et le suivi visuel. La commande autonome ne connaît pas
les profils de l’application et n’ajoute aucun filigrane.

Codes de sortie 0 pour un succès, 1 pour un refus, 2 pour une syntaxe
incorrecte et 3 pour une confirmation périmée ou erronée. La sortie JSON
ne reproduit aucun avis, chemin, nom ou pixel.

## Formats privés et limites

Le dossier `capture-craft/relecture` version 1 contient un identifiant local,
le titre, les vues et leurs rendus PNG opaques, les fils et leur historique.
La révision lie le dossier, les titres et les légendes aux versions et aux
pixels courants, indépendamment des avis reçus. Le retour
`capture-craft/retour` version 1 lie chaque message à cette révision. La vue
est indexée depuis zéro. Une zone est absente pour l’ensemble ou décrite
par quatre entiers x, y, largeur et hauteur en pixels. Un point occupe 1 × 1.
Le champ `parent` d’une réponse indique le message initial de son fil.

Limites cumulées de 128 vues, 32 versions par vue, 50 331 648 pixels au total, 128 Mio par dossier, 4 Mio par retour
et 4 096 messages. Les commentaires et les motifs restent en clair.
Une pièce jointe HTML peut être bloquée par la messagerie de l’organisation.
Respecte les restrictions de diffusion du destinataire.
