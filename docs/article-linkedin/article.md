# Capture-Craft : le même outil de capture d'écran sur Mac et sur PC, que mes agents savent aussi utiliser

![Capture-Craft : « Un geste, deux systèmes. » L'éditeur, avec un journal annoté et sa bibliothèque, et ccraft qui rend la même image dans un terminal.](images/00-couverture.jpg)

Je travaille en alternance sur un MacBook et sur des PC sous Windows. Une bonne partie de
mon travail d'analyste, de développeur et d'architecte passe par des captures d'écran : la
preuve d'un bug dans un ticket, un mode opératoire en cinq étapes, l'illustration d'un
document d'analyse, une référence que je garde sous les yeux.

Pendant longtemps, j'ai eu deux outils pour ça : CleanShot X sur le Mac, Snagit sur le PC.
Deux raccourcis, deux dossiers, deux façons d'annoter, et des annotations que l'un ne
reprend pas chez l'autre. Je voulais aussi un outil sans compte, sans abonnement et sans
nuage. Et aucun des deux ne se pilote par un script, alors qu'une part croissante de mon travail est faite par
des agents de code, qui ont eux aussi besoin d'annoter une capture, et surtout d'en masquer
les secrets avant de la partager.

J'ai donc écrit **Capture-Craft**. Il reprend le chemin court de CleanShot X (une vignette
après la capture, et on décide quoi en faire) et le complète par ce que Snagit fait de mieux :
une bibliothèque qui dure et des styles cohérents. C'est le même outil sous macOS et sous
Windows, sans compte, sans nuage, et il se pilote aussi en ligne de commande.

## À la souris : un geste, puis l'éditeur si on le veut

Le raccourci (`⇧⌘4` sur Mac, `Impr. écran` sur PC) **fige tous les écrans** : un menu ouvert
ou une infobulle restent à l'image pendant qu'on choisit. On trace une zone, avec sa taille
en pixels réels et une loupe, ou on prend une fenêtre (`W`). `T` lit le texte de la zone et
le met dans le presse-papiers. Une vignette apparaît alors dans un coin, et la capture est
déjà rangée. Depuis la vignette, on la copie, on la glisse dans une autre application, on
l'épingle au-dessus de tout ou on l'ouvre dans l'éditeur.

![L'éditeur de Capture-Craft : une capture de journal annotée, avec deux étapes numérotées, deux bulles et trois mosaïques ; la bibliothèque en tiroir à gauche.](images/02-editeur.png)

L'éditeur rassemble quatorze outils sur une seule rangée : flèche, rectangle, texte, bulle,
étapes numérotées, projecteur, loupe, tampon, masque, etc. Chaque outil retient son propre
style, et un thème regroupe ces styles sous un nom qu'on rappelle d'un geste. Deux choix
comptent particulièrement pour moi :

- **un masque détruit ce qu'il couvre.** La mosaïque remplace les pixels, alors qu'un flou
  peut parfois se défaire. L'image qui sort ne contient plus l'adresse, le courriel ou le
  jeton ;
- **le masquage assisté** lit l'image et propose de masquer les courriels, les adresses IP,
  les jetons ou les numéros qu'il y trouve. Rien n'est masqué d'office : chaque zone est
  proposée décochée, et on choisit ce qu'on masque.

![La bibliothèque de Capture-Craft : les captures rangées par mois, chacune avec son application et son heure.](images/03-bibliotheque.png)

Les captures vivent dans un **dossier ordinaire**, `Images/Capture-Craft`, sur la machine.
Chaque capture y est une image PNG aplatie, au nom daté. L'original et ses annotations sont
rangés à part, ce qui permet de les corriger plus tard. Le dossier se lit sans l'outil. La
bibliothèque note l'application, la fenêtre et l'heure de chaque capture, range les captures
par mois ou par projet, et permet de les retrouver par recherche. Elle sait aussi exporter
plusieurs captures en un mode opératoire : un dossier qui contient un `README.md` et une
image par étape.

## En ligne de commande : `ccraft`

Chaque archive contient aussi `ccraft`, la ligne de commande. Une capture annotée y est un
**document JSON** : l'image d'origine, et la liste de ce qu'on pose dessus. `ccraft rendre`
aplatit ce document en PNG. Il utilise **le même code de dessin que l'application**, si bien
qu'un même document donne la même image sur toutes les machines. Chaque commande décrit en
JSON ce qu'elle a produit et rend un code de retour clair (0 si elle a réussi, 1 si elle a
refusé, 2 si elle a été mal appelée), ce qui permet de l'enchaîner dans un script.

![Un terminal : ccraft nouveau, reperer et rendre sur une capture de journal, puis l'image obtenue, où l'adresse, le courriel et le jeton sont masqués.](images/04-ligne-de-commande.png)

`ccraft reperer` dessine une grille dont chaque ligne porte sa coordonnée en pixels de
l'image, pour placer une annotation sans deviner où elle tombera. `ccraft accoler` assemble
deux captures, `ccraft mode-operatoire` exporte une suite d'étapes, et `ccraft aide document`
décrit le format tel que la version installée le lit.

## Avec des agents, et avec Lineside

La ligne de commande est faite pour être utilisée par un agent. Capture-Craft livre un
**skill** pour Claude Code, `skills/capture-craft`, qui lui apprend à annoter et à masquer une
capture avec `ccraft`. Le skill impose une méthode, parce qu'un masque mal placé ne protège
rien et que rien ne le signale :

1. l'agent lit les coordonnées sur la grille de `reperer`, et ne les estime jamais à l'œil ;
2. il vérifie **chaque masque de près**, sur une vue agrandie de la zone ;
3. il ne partage que l'image aplatie, jamais le document, qui désigne l'original où les
   secrets sont encore en clair.

![La vue agrandie que l'agent regarde pour vérifier ses masques : les mosaïques couvrent entièrement l'adresse, le courriel et le jeton.](images/05-verification-des-masques.png)

Je mène ces agents dans [Lineside](https://lineside.yg-devworks.com), mon poste de conduite
pour agents de code : plusieurs agents en parallèle, sur plusieurs projets, chacun sur sa
propre voie, c'est-à-dire sa branche et son dossier de travail. Quand un agent annote la
preuve d'un bug ou les étapes d'une documentation, l'image qu'il produit dans sa voie
apparaît dans l'explorateur d'assets de Lineside, où je l'ouvre ou la télécharge.

Capture-Craft est d'ailleurs lui-même développé de cette façon : chaque ticket a sa voie
dans Lineside, et les vérifications du projet se lancent depuis le rail de Lineside. Le skill
est vérifié en continu contre `ccraft` : un exemple que `ccraft` ne sait pas rendre, ou une
commande qu'il ne connaît pas, fait échouer les tests.

## Ce qu'il n'est pas

Capture-Craft n'a pas de compte, pas de nuage, pas d'abonnement, et il ne fait pas de vidéo.
Il travaille sur la machine et y range des fichiers. Il fait des images, et seulement des
images. Son code est ouvert, sous licence MIT ou Apache 2.0, au choix. C'est un projet
personnel, toujours en développement. Si vous rencontrez un problème ou avez une idée, ouvrez
un ticket.

## L'installer, puis l'oublier

Tout se trouve sur le site : **[capture-craft.yg-devworks.com](https://capture-craft.yg-devworks.com/fr/)**,
avec [la page de téléchargement](https://capture-craft.yg-devworks.com/fr/telecharger/) et
[le guide pas à pas](https://capture-craft.yg-devworks.com/fr/guide/). Le téléchargement ne
demande pas de compte.

- **macOS** 14 ou plus récent, sur processeur Apple : l'application est signée et notarisée.
  On la glisse dans le dossier Applications, puis on l'ouvre.
- **Windows 11**, sur processeur Intel ou AMD : la version actuelle n'est pas encore signée.
  Au premier lancement, Windows affiche un avertissement : cliquez sur « Informations
  complémentaires », puis sur « Exécuter quand même ».
- **Linux** : l'éditeur, la bibliothèque et la ligne de commande sont disponibles, mais pas
  encore la capture d'écran.

![Les réglages de Capture-Craft : la langue, et les mises à jour, automatiques par défaut.](images/06-mises-a-jour.png)

**Une fois installé, Capture-Craft se met à jour tout seul.** Il vérifie au lancement, puis
une fois par jour, si une nouvelle version est publiée. Si c'est le cas, il la télécharge,
vérifie son empreinte (et sa signature sur Mac) et l'installe. La nouvelle version prend
effet au relancement suivant, sans interrompre le travail en cours. Dans les réglages, on
peut préférer qu'il demande d'abord, ou qu'il ne contacte aucun serveur. Seule exception :
s'il est installé dans un dossier où l'on n'a pas le droit d'écrire, il ne peut pas se mettre
à jour. Il le signale alors, et il faut installer la nouvelle version à la main.

👉 **[Télécharger Capture-Craft](https://capture-craft.yg-devworks.com/fr/telecharger/)**
