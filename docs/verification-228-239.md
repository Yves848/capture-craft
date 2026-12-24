# Vérifier les issues 228 à 239

Le commit `865b505` contient **Montrer en direct**. Depuis la bibliothèque,
choisir l’écran à droite du viseur puis **Essayer avec E42**. La simulation
utilise des images fictives. Voir le [manuel](montrer-en-direct.md) et le
[parcours d’essai](../essai/NOTES-PAR-VERSION.md).

## Parcours à essayer

| Issue | Geste et résultat attendu |
| --- | --- |
| [228](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/228) | Depuis la bibliothèque, ouvrir la palette flottante, la déplacer et la réduire. La commande de pause reste disponible. Ctrl + Maj + F8 met le public en attente. |
| [229](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/229) | Tracer au crayon, surligner, placer une flèche, un rectangle, une ellipse, un texte et deux numéros. Déplacer un objet et effacer les dessins. |
| [230](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/230) | Après un geste, retrouver Interagir. Verrouiller le crayon pour enchaîner les gestes. Échap rend la main. Les clics restent dans leur fenêtre. |
| [231](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/231) | Essayer 2, 5 et 10 secondes puis Permanent. Garder une étape juste avant qu’un trait disparaisse et le retrouver dans la copie. |
| [232](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/232) | Survoler E42 et cliquer avec le laser. Changer sa couleur, retirer le halo et désactiver la traînée et l’impulsion. |
| [233](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/233) | Déplacer le projecteur et la loupe, puis zoomer sur le nom masqué. Échap retrouve le cadre complet. |
| [234](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/234) | Figer le transfert, relancer la simulation et annoter la vue figée. Reprendre le direct pour voir le transfert repartir. |
| [235](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/235) | Passer au tableau, changer de fond et revenir à Source. Le schéma reste sur le tableau. La source conserve ses propres objets. |
| [236](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/236) | Disposer les deux fenêtres côte à côte. La fenêtre Public affiche le contenu ou le message de pause sans commandes. |
| [237](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/237) | Retirer un masque sur l’aperçu privé. Contrôler l’attente côté public. Refaire le masque et vérifier le cadre. Essayer de recouvrir la source réelle et vérifier la suspension. |
| [238](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/238) | Garder E42, éditer la copie et sa légende. Retrouver le brouillon privé et ses objets dans Guides et versions. |
| [239](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/239) | Enregistrer les changements de vue puis les ouvrir dans Démo courte. Relire le GIF et le MP4 et contrôler les fichiers du dossier complet. |

## Contrôles effectués

Le contrôle complet `sh scripts/verifier.sh` passe, y compris les contrôles
de compilation Windows MSVC et macOS ARM64. Les onze tests du direct portent
sur le rendu, les délais, la confidentialité, le transfert et la sauvegarde.
Les nombres suivants incluent les tests des ateliers précédents.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 530 réussis | 678 réussis, 1 ignoré |
| macOS sur Apple Silicon | 530 réussis | 653 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 529 réussis | 642 réussis, 1 échec, 1 ignoré |

La vérification des empreintes des cinq exécutables, le contrôle du ZIP
privé et la vérification de la signature locale de l’application Mac ont
réussi. Le Mac a reçu l’essai dans `~/Downloads/capture-craft-865b505/`.
Les deux constructions donnent les mêmes empreintes pour les images de
référence avec et sans filigrane.

## Deux fenêtres sur des bureaux isolés

Avec les exécutables livrés sous Linux en français et sous Wine en anglais,
la simulation E42 ouvre une seconde fenêtre sans commandes. Dans chacun
des deux essais, les pixels du public sont identiques à trois moments.
L’alerte est entourée, puis la source est relancée pendant le gel, puis
la vue est retrouvée après un passage au tableau quadrillé. La reprise
explicite montre le nouvel état. La mise en attente retire l’image.

Sous Linux, la palette se déplace et se réduit de 635 × 145 à 400 × 54.
Ctrl + Maj + F8 met le public en attente. Un second essai compare l’attente
avant, pendant et après la suppression et la pose d’un masque dans l’aperçu
privé. Les pixels publics restent identiques. Le laser, une ellipse de deux
secondes et la loupe modifient ensuite la vue. L’expiration ou Échap retrouve
exactement les pixels de départ.

Le brouillon privé contient l’ellipse comme objet du document. La lecture
des pixels du PNG de base confirme que le nom de l’archive a déjà été
occulté. Le test automatisé rouvre aussi un brouillon légendé et vérifie
l’objet numéroté après chargement.

## Relecture des sorties

Le film Linux est repris dans Démo courte. FFmpeg décode entièrement les
deux fichiers. FFprobe relève une seule piste vidéo de 800 × 278 pixels,
avec cinq images. La différence de durée vient de la résolution au centième
de seconde du GIF.

| Vue | MP4 H.264 | GIF |
| --- | --- | --- |
| Erreur | 0 s | 0 s |
| Erreur entourée | 1,484 s | 1,48 s |
| Tableau | 7,907 s | 7,91 s |
| Retour au gel | 9,214 s | 9,21 s |
| Reprise | 10,435 s | 10,44 s |
| Fin | 11,565 s | 11,57 s |

La zone masquée reste sombre dans toutes les vues de la source décodées.
Le dossier complet contient trois PNG, un ticket, un guide et un GIF
identique à celui enregistré séparément.

Sous Wine, Démo courte retrouve les cinq vues de la présentation de
9,986 secondes. Les aperçus encodés s’ouvrent en GIF et en MP4 à 800 × 278.

## Guide et limites

Les 24 contrôles du site passent. Les six nouvelles fiches en français et
en anglais portent le repère **En essai**. Les 88 fiches sont accessibles,
dont 57 en essai. Le parcours dans Chromium couvre les largeurs de 320,
390, 875 et 1 440 pixels. Le guide reste lisible sans JavaScript.

Les onze tests ciblés du direct passent sur les trois systèmes d’essai.
Sous Wine, le seul test en échec dans la suite complète est le test existant
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`.
Le préfixe de test ne fournit aucune des polices Segoe UI recherchées.

Dans un autre bureau isolé sous Wine, la sélection d’une fenêtre Bloc-notes
a abouti à une suspension. Aucune image n’a été diffusée. Les essais de
présentation réussis utilisent la simulation locale. Vérifier la capture
d’une vraie application et le partage avec un correspondant sur Windows
natif, macOS et Hyprland. Sous Linux, pointer sur l’aperçu. Les masques
sont fixes et exigent une nouvelle vérification si le contenu se déplace.
