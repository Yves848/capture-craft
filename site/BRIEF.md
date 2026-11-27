# Le site de Capture-Craft : le brief de l'accueil

Le brief de la page d'accueil : ce qu'elle doit faire comprendre, dans quel ordre, et son
moment fort. Le guide et la page de téléchargement sont des pages de lecture et d'action, et
n'en relèvent pas. La direction visuelle est décrite dans [DESIGN.md](DESIGN.md), la décision
technique dans l'[ADR 0016](../docs/adr/0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md).

**Origine des réponses.** L'issue #12 a fixé le site le 2026-11-19 : trois parties
(présentation, guide, téléchargement), deux langues, un effet « WOW ». L'issue #52 le met à
jour pour les versions 0.7 à 0.9.1 et en relève le niveau avec les skills Impeccable et
Hallmark. Yves a tranché deux questions le 2026-11-27, données ci-dessous telles qu'il les a
choisies. Le reste est écrit par l'agent et marqué comme tel.

## Les réponses

| Question | Réponse | Source |
|---|---|---|
| Direction | « Refonte complète Hallmark » : un nouveau monde remplace « La notice » ; le contenu, les liens et les contraintes restent | Yves (#52) |
| Images | « Écrans dessinés » : l'éditeur 0.9 et ses outils, redessinés aux couleurs de l'application, sans vraie capture | Yves (#52) |
| Langues | Français + anglais | Yves (#12) |
| Téléchargement | Les trois archives de la version de `site.json`, et la construction depuis les sources (ADR 0015) | Yves (#12) |
| Adresse | `capture-craft.yg-devworks.com` | Yves (#12) |
| Thème | Cobalt, tiré parmi trois par Hallmark : papier froid, filets, touches de clavier qui s'enfoncent, coins coupés, un seul bleu, celui de l'icône | agent, au tirage |
| Parcours | Le geste et l'éditeur, puis ce qu'il remplace, puis la chaîne complète, puis les outils un à un, puis l'essai à la main, puis ce qui reste sur le disque, puis les questions, puis la version | agent |
| Matière disponible | Aucune photo, aucune vidéo, aucun chiffre, aucune citation, aucun logo. L'application est dessinée en HTML et SVG, et rien n'est inventé pour remplir | agent |

## La forme : une page de questions

Chaque section répond à une question qu'un visiteur pose, et son titre est cette question :
« Pourquoi pas l'outil du système ? », « Que fait le raccourci ? », « Qu'y a-t-il dans
l'éditeur ? », « Et à la main ? », « Où vont les captures ? », puis « Les autres questions ».

- **Navigation.** Un bandeau : les pages à gauche, la marque au centre, les langues à droite.
  Pas de barre de progression. Pendant la chaîne, l'étape en cours se lit dans la colonne de
  gauche, et les autres s'estompent.
- **Ouverture.** Le titre, une phrase et deux touches de téléchargement, le système du
  visiteur en premier. À côté, l'éditeur 0.9 dessiné en entier : sa rangée de quatorze
  outils, et une capture de ticket annotée au projecteur, à la loupe, à la bulle, aux numéros
  et au masque. Derrière, un champ de signes qui s'écarte du texte et suit le pointeur d'une
  loupe.
- **Séquence.** Ouverture, pourquoi (Mac et PC côte à côte, puis ce que l'outil refuse),
  chaîne, outils, essai, fichiers, questions, version.
- **Fermeture.** Les trois archives de la version, chacune sous le nom de son fichier, puis
  le flux des versions et le guide.
- **Interdits.** Pas de vidéo, pas de dégradé, pas de chiffre, de témoignage ni de logo
  inventés, pas de barre de système ni de fenêtre de navigateur dessinée, pas de texte
  cinétique, pas d'indication « faites défiler », pas de code tiers.

## Le geste signature

**La chaîne, de l'écran figé à la bibliothèque, épinglée à côté de ses cinq étapes.** La
scène tient à l'écran pendant que les étapes défilent à sa gauche, et change d'état à chaque
étape : l'écran se fige sous la consigne de l'application, la zone se trace avec sa cote en
pixels réels et la loupe, la vignette paraît dans le coin avec Copier et Annoter, l'éditeur
annote, la bibliothèque range la capture en tête du mois. L'essai, plus bas, rend le même
écran figé au visiteur, qui trace sa zone et l'annote avec les lettres de l'application. Rien
n'est capturé, rien n'est envoyé.

## La courbe du ressenti

| Section | Ressenti | Ce qui le provoque |
|---|---|---|
| Ouverture | Reconnaissance | L'éditeur réel, sa rangée d'outils, et une capture de ticket annotée comme on en fait chaque semaine |
| Pourquoi | Agacement nommé, puis soulagement | Deux systèmes, deux gestes, deux dossiers ; un seul outil des deux côtés, et ce qu'il refuse : compte, nuage, abonnement, vidéo |
| Chaîne | Compréhension, **le sommet** | Le raccourci déroulé pas à pas, de l'écran figé à la bibliothèque |
| Outils | Curiosité | Une touche par outil ; cinq outils sur la même capture, un à la fois |
| Essai | Maîtrise | Le même écran figé, cette fois à la main |
| Fichiers | Confiance | Des fichiers datés au nom lisible, rangés par mois, dans un dossier à soi |
| Questions | Précision | Des réponses courtes, et l'état réel de chaque morceau : fait, à l'essai, prévu |
| Version | Résolution | Trois archives, le nom du fichier sous chaque système |

**Le sommet** est la chaîne, sur 3,5 hauteurs d'écran à 1440 × 900, la plus longue de la
page de loin. Ce qu'un visiteur en dirait : « J'ai vu le raccourci faire toute la capture,
étape par étape, dans le vrai éditeur. »

**C'est le site où** l'éditeur lui-même ouvre la page, puis où l'on fait la capture soi-même.

## Le relevé

Les mesures sont prises le 2026-11-27 sur `/fr/`. La longueur totale est de 11,2 hauteurs
d'écran à 1440 × 900, et de 11,1 à 390 × 844. Il y a huit sections. En hauteurs d'écran :

| Section | 1440 × 900 | 390 × 844 | Procédé |
|---|---|---|---|
| Ouverture | 0,9 | 1,0 | champ de signes sur un `canvas`, à 30 images par seconde, en pause hors de l'écran |
| Pourquoi | 0,9 | 1,5 | une table, une liste |
| Chaîne | 3,5 | 1,5 | scène épinglée (`position: sticky`), suivie par `IntersectionObserver` |
| Outils | 0,9 | 1,2 | boutons radio en touches de clavier, bascule en CSS (`:has()`), lettres au clavier |
| Essai | 1,6 | 1,0 | surface vivante, au pointeur et au clavier |
| Fichiers | 0,9 | 1,4 | une table, qui se lit en blocs sur un téléphone |
| Questions | 1,2 | 1,2 | `details` |
| Version | 0,8 | 1,4 | trois archives |

Sous 60 rem, la scène de la chaîne ne s'épingle plus : elle montre l'éditeur annoté, et les
cinq étapes se lisent à la suite. Sous `prefers-reduced-motion`, le champ de signes est une
seule image fixe, et les états de la chaîne changent sans fondu. Sans script, le champ est
une trame de points en CSS, la chaîne montre l'éditeur annoté, les outils basculent toujours
(en CSS), et l'essai dit qu'il demande JavaScript.
