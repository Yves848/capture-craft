# Le site de Capture-Craft : le brief du défilement

Le brief de la page d'accueil, au sens de Scroll-Craft : ce qu'elle doit faire ressentir,
dans quel ordre, et son moment fort. Le guide et la page de téléchargement sont des pages de
lecture et n'en relèvent pas. La direction visuelle est décrite dans [DESIGN.md](DESIGN.md),
la décision technique dans l'[ADR 0016](../docs/adr/0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md).

**Origine des réponses.** Interview partielle. L'issue #12 fixe le besoin : un site très
attirant, en trois parties (présentation, guide, téléchargement), multilingue, avec un effet
« WOW ». Yves a tranché cinq questions le 2026-11-19, données ci-dessous telles qu'il les a
choisies. Le reste est écrit par l'agent et marqué comme tel.

## Les réponses

| Question | Réponse | Source |
|---|---|---|
| Direction | « La notice (le tirage) » | Yves |
| Moment fort | « La capture jouée au défilement » | Yves |
| Langues | « Français + anglais » | Yves |
| Téléchargement | « Pas encore + sources » : aucune version publiée (aucun tag n'est posé, ADR 0015), le flux des versions et la construction depuis les sources | Yves |
| Adresse | `capture-craft.yg-devworks.com` | Yves |
| Ambiance | Une notice d'appareil bien imprimée : traits nets, renvois numérotés, cotes, fiche technique. Bleu franc, encre, un jaune de surligneur | agent |
| Parcours | Le geste, puis ce qu'il remplace, puis la chaîne complète, puis l'essai à la main, puis ce qui reste sur le disque | agent |
| Énergie | Forte à l'ouverture, retombée nette avant la chaîne, sommet sur la chaîne, calme et précise à la fin | agent |
| Ce qu'aucun site ne fait | La page se fige sous la molette comme l'écran sous le raccourci, et rend la main pour une vraie capture d'essai | agent, depuis la réponse « moment fort » |
| Matière disponible | Aucune photo ni vidéo. Le monde est dessiné : l'outil est un objet d'écran, et une notice est illustrée par nature | agent |

## La grammaire : la notice

Aucune des huit grammaires de Scroll-Craft ne tient. Le film d'un seul tenant interdit une
séquence visible, or une notice numérote ses étapes. L'éditorial par chapitres interdit le
texte épinglé en fondu, qui est justement la chaîne. La grammaire est donc décrite ici,
avec ses interdits :

- **Navigation.** Pas de barre de progression. Les renvois numérotés de la procédure (1 à 6)
  se tiennent dans la marge pendant la chaîne et l'essai, et l'étape en cours s'y remplit.
  Sous 1180 px, la marge n'a pas la place : cinq traits sous l'étape de la chaîne en tiennent
  lieu, et rien d'autre.
- **Ouverture.** Une figure légendée. Le titre est tenu dans une sélection, avec ses coins et
  sa cote en pixels. Trois renvois désignent les touches, la zone et la vignette, et la
  vignette porte les deux actions.
- **Séquence.** Figure, comparaison, silence, procédure épinglée, essai, nomenclature des
  fichiers, fiche technique, plaque.
- **Fermeture.** La plaque du constructeur : l'état réel (pas encore publiée) et les deux
  actions. Depuis la version 0.1.0 (2026-11-19), l'état réel est la version publiée, et les
  actions sont Télécharger et Suivre les versions.
- **Interdits.** Pas de vidéo pilotée par le défilement, pas de dégradé continu, pas de
  bouton aimanté, pas de texte cinétique, pas de fond photographique, pas d'indication
  « faites défiler ».

## Le geste signature

**La capture jouée au défilement, puis rendue.** Pendant la chaîne, la page elle-même se
fige : l'horloge de la barre des menus s'arrête et un voile tombe. Le défilement trace la
zone, avec sa cote en pixels réels et la loupe. Puis viennent la vignette, l'éditeur (une
lettre par outil, le masque en mosaïque) et la bibliothèque. À l'étape 6, la page rend le
même écran figé au visiteur, qui trace sa zone et l'annote avec les lettres de
l'application. Rien n'est capturé, rien n'est envoyé.

## La courbe du ressenti

| Acte | Ressenti | Ce qui le provoque |
|---|---|---|
| Couverture | Reconnaissance | Le titre est tenu comme une sélection : coins, cote, renvois, les vraies touches du système du visiteur |
| Avant | Agacement nommé | Deux machines, deux outils ; le volet « après » balaie la comparaison |
| Silence | Attente | Une seule touche, rien d'autre à l'écran (silence voulu, pas du défilement mort) |
| Chaîne | Émerveillement, **le sommet** | La page se fige sous la molette ; la zone se trace, la vignette paraît, l'éditeur annote, la bibliothèque range |
| Essai | Maîtrise | Le même écran figé, cette fois à la main |
| Fichiers | Confiance | Des fichiers datés au nom lisible, défilés comme une nomenclature |
| Fiche | Précision | Les caractéristiques, et l'état réel de chaque morceau : fait, à l'essai, prévu |
| Plaque | Résolution | Pas encore publiée, dit franchement ; suivre la première version |

**Le sommet** est la chaîne, sur 5,6 hauteurs d'écran, la plus longue de la page de loin.
L'acte qui la précède, le silence, est le plus calme. Ce qu'un visiteur en dirait :
« L'écran s'est figé pendant que je faisais défiler, et la capture s'est faite toute seule. »

**C'est le site où** l'écran se fige sous ta molette, puis où tu fais la capture toi-même.

## Le relevé

Les mesures sont prises le 2026-11-19 sur `/fr/`, après la relecture finale. La longueur
totale est de 14,9 hauteurs d'écran à 1440 × 900, et de 15,7 à 390 × 844. Il y a huit
actes. En hauteurs d'écran, à 1440 × 900 :

| Acte | Hauteur | Procédé |
|---|---|---|
| Couverture | 1,0 | acte `flow` ; `data-sc-parallax` sur deux plans dessinés (le bureau, la flèche) devant l'aplat |
| Avant | 1,0 | acte `flow` ; `data-sc-reveal` : le volet « après » balaie l'« avant » |
| Silence | 0,9 | hors moteur : le script de la page enfonce la touche |
| Chaîne | 5,6 | `pin` |
| Essai | 1,5 | surface vivante, au pointeur et au clavier |
| Fichiers | 2,6 | `pan` |
| Fiche | 1,3 | hors moteur : une page de lecture |
| Plaque | 0,7 | hors moteur |

Cela fait cinq familles de procédés (parallaxe, balayage, épinglage, surface vivante,
défilement en travers), sans deux fois la même d'affilée, et aucun `scrub`.

Sous `prefers-reduced-motion`, rien n'est épinglé. Les étapes de la chaîne se lisent à la
suite, les deux dessins d'« Avant » se suivent au lieu de se recouvrir, le rail des fichiers
se pose en grille, et l'essai reste entier.
