# Épingles et recette graphique

Pour garder un détail à l’écran, ouvre la capture dans l’éditeur et cherche
**recette** dans les actions (⌘ K ou Ctrl K). Dans la bibliothèque, utilise
le menu contextuel. Avec deux captures sélectionnées, vérifie les noms en
bas de la fenêtre pour connaître l’ordre de la comparaison.

## Garder une référence sous les yeux

Trace un rectangle sur la référence ou saisis ses coordonnées en pixels.
Donne un nom au groupe puis clique sur **Épingler la sélection**. L’épingle
reprend le rendu aplati, recadrage et masques compris. Elle ne modifie pas
le document. Chaque épingle garde les pixels de sa création. Si tu ajoutes
un masque ensuite, ferme l’ancienne épingle et recrée-la.

**Enregistrer le groupe** conserve une copie locale de ses images, de leur
position, du zoom et de leur présentation. **Restaurer** remplace les
épingles ouvertes du même groupe. Une position hors écran est ramenée sur
un écran disponible. La fenêtre externe n’est jamais rattachée d’office.

Sélectionne l’épingle dans le panneau ou coche **Barre flottante**. Les
modes de comparaison laissent passer les clics. Reviens à **Image** pour
la déplacer. La commande de déverrouillage de l’accueil reste accessible.

| Vue | Usage |
| --- | --- |
| Transparence | Ajuster l’opacité quand le système le permet. |
| Volet | Découvrir la cible en déplaçant la limite droite de l’épingle. |
| Alternance | Afficher ou masquer la référence au même endroit. |
| Contours | Régler la sensibilité pour distinguer les bords. |
| Écarts | Retrouver la preuve du dernier contrôle valide dans l’atelier. |

**Actualiser les fenêtres** propose les cibles disponibles sur macOS,
Windows et Hyprland. Choisis-en une, puis ajuste la position de l’épingle.
L’ajustement reste quand la fenêtre se déplace ensuite.
Le suivi consulte la liste des fenêtres. Il suspend l’épingle si la cible
disparaît, change de taille, de titre ou de densité. Sélectionne à nouveau
la fenêtre après avoir vérifié son identité. Si le bureau ne permet pas
ce suivi, déplace l’épingle à la main et ouvre une observation depuis un
fichier. Le rendu des transparences dépend du compositeur.

## Mesurer un changement

**Prendre à l’écran** demande une zone. **Capturer cette fenêtre** vérifie
la cible et sa visibilité. Chaque prise est ponctuelle. L’observation et
la preuve restent figées pendant que tu travailles dans l’autre application.

1. Dans **Recalage**, essaie le mode automatique. Si le résultat est
   **Non vérifié**, désigne deux angles distinctifs A et B, espacés d’au
   moins 16 px et situés hors des zones de contrôle. Les deux motifs de
   9 × 9 px doivent indiquer le même déplacement, dans une recherche de
   ±48 px par axe. Le mode **Manuel** accepte une translation connue.
2. Corrige au besoin le nombre de pixels par unité logique de chaque image.
   Le zoom de la toile et la taille de l’épingle ne changent aucune mesure.
   Les règles Stricte et Mobile nécessitent des densités identiques. Sinon,
   le résultat est **Non vérifié**. En Chromatique, un écart entre deux
   densités ne compte que sur un aplat : les bords changent avec l’échelle.
3. Dans **Zones**, encadre chaque composant et ajoute sa règle. Deux zones
   ne peuvent pas se chevaucher. Pour ajuster une règle, clique dessus, change
   ses valeurs ou retrace-la, puis **Mettre à jour la règle**. Sans règle de composant, l’atelier cherche
   les régions différentes dans la surface commune hors exclusions.
4. Clique sur **Vérifier**. Les flèches parcourent les mesures. Le déplacement
   brut inclut le mouvement global. L’écart local est mesuré après recalage,
   en pixels de la référence. Vérifie la surface commune indiquée avec le
   résultat. Un élément ambigu ou hors champ ne reçoit pas de verdict favorable.

| Règle | Critère |
| --- | --- |
| Stricte | Tous les canaux de chaque pixel doivent être identiques. |
| Géométrique | Les quatre bords déterminent la position et les dimensions. La tolérance est en pixels. |
| Dynamique | Le cadre doit rester en place. Le contenu peut changer. |
| Mobile | L’objet peut se déplacer dans la tolérance. Taille et contenu doivent rester identiques. |
| Chromatique | L’écart maximal par canal RGBA ne doit pas dépasser la tolérance. |
| Ignorée | La zone reste visible dans les preuves, hors des mesures. |
| Confidentielle | Un aplat remplace la zone sur les deux vues recalées et les preuves. |

La détection géométrique vise les composants rectangulaires aux bords
contrastés. Une rotation ou une transformation en perspective demande une
autre prise. Les zones confidentielles suivent le recalage global. Si une
donnée sensible peut changer de place, couvre toutes ses positions ou masque
chaque source avant d’ouvrir l’atelier.

## Documenter et rejouer

**Exporter les preuves…** crée un nouveau dossier avec `reference.png`,
`observation.png` recalée, `ecarts.png`, `controle.json` et `ticket.md`.
**Destination** choisit la notation du texte. Pour Jira, le fichier s’appelle
`ticket.txt`. **Copier le ticket** prépare le même texte à relire dans GitLab,
GitHub ou Jira. Aucun envoi automatique n’a lieu.

**Conserver ce contrôle** archive les mêmes fichiers localement. Rouvre la
même référence et choisis **Reprendre ces règles** dans **Résultats**.
Ouvre une nouvelle observation ou utilise **Vérifier la correction** pour
reprendre une zone à l’écran. À règles identiques, le résultat distingue
correction, régression, absence de changement et contrôle à vérifier.
Une nouvelle prise ou une modification des critères invalide la preuve courante.

Les répertoires `epingles` et `recettes` se trouvent à côté de la configuration.
Les enregistrements se font sur demande. L’historique présente les 100 derniers
dossiers examinés par référence et écarte les images dont l’empreinte a changé.
Le profil Confidentiel interdit l’atelier. Il ne supprime pas les archives déjà
enregistrées sous un autre profil.

Retrouve l’[essai de réservation](../essai/NOTES-PAR-VERSION.md) et ses trois images.
