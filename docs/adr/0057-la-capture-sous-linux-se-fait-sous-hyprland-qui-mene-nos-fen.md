# ADR 0057 — La capture sous Linux se fait sous Hyprland, qui mène nos fenêtres

- **Date** : 2026-12-19
- **Statut** : proposé
- **Portée** : toute la chaîne de capture sous Linux — `app/src/linux/`, `app/src/capture/linux.rs`,
  `app/src/lecture/linux.rs`, `app/src/plateforme.rs`, `app/src/raccourci.rs` — et son banc,
  `scripts/banc-linux/`. Remplace la recommandation « portail de bureau et PipeWire » de
  `docs/proposition.md`.

## Contexte

Sous Linux, l'application tournait avec une capture factice : deux écrans inventés. L'issue #82
demande que chaque fonction de la capture de Windows et de macOS existe sous Linux, et nomme le
système visé : Omarchy, donc Hyprland, un compositeur Wayland.

Or la chaîne repose sur ce que Wayland refuse à une application : connaître et choisir la place
de ses fenêtres, les mettre au-dessus de tout, les cacher, prendre une touche du clavier dans
tout le système, lire l'écran, savoir quelles fenêtres s'y trouvent. winit 0.30 n'y offre pas non
plus le glisser-déposer. Sans cela, il n'y a ni sélection sur l'écran figé, ni vignette dans un
coin, ni épingle.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Parler à Hyprland par son IPC, et à `grim` pour l'image** | Toutes les fonctions, avec les fenêtres d'eframe que les autres systèmes emploient déjà : des règles les placent, les épinglent, leur donnent coins et opacité ; un lien prend la touche. Aucune autorisation à demander | Un seul compositeur. Le protocole est du Lua propre à Hyprland, qui change de version en version. `grim` et `tesseract` sont à installer | **retenue** |
| Le portail de bureau et PipeWire | La plus tentante, et la recommandation d'origine : le seul chemin commun à GNOME, KDE et Hyprland | Une demande d'autorisation, aucune liste des fenêtres, et surtout aucun moyen de placer une vignette ou une épingle : il rend l'image, pas la chaîne. Celui d'Hyprland ne porte pas les raccourcis d'Impr. écran sans un lien à écrire à la main | écartée : elle laisserait l'issue aux trois quarts ouverte |
| `wlr-layer-shell` pour la sélection, les vignettes et les épingles | Le protocole fait pour cela, commun à Sway et Hyprland | eframe ne sait pas y dessiner : une seconde pile d'affichage, de saisie et de menus, pour Linux seul | écartée : un second programme à tenir |
| Passer par XWayland | Les fenêtres se placent comme sous X11 | L'image des écrans y est noire, la densité fausse, et la touche ne se prend que dans les fenêtres X11 : des pannes muettes | écartée |

## Décision

**Sous Linux, la capture demande Hyprland : il mène nos fenêtres et nos raccourcis par son IPC,
`grim` rend l'image des écrans, et Tesseract lit le texte.** Ailleurs, l'application le dit, et
l'éditeur, la bibliothèque et `ccraft` marchent comme avant.

- **Nos fenêtres se reconnaissent à leur classe et à leur titre.** Toute fenêtre de l'application
  porte `plateforme::APPLICATION` ; une règle la place avant qu'elle s'ouvre.
- **La sélection s'ouvre dans un espace spécial par écran**, devant la barre et devant une fenêtre
  en plein écran, sans l'en faire sortir. Cet espace se ferme avant qu'une autre fenêtre s'ouvre,
  et celui qui était ouvert est rendu.
- **Ce qui se cache attend dans un espace ordinaire**, jamais dans un espace spécial : Hyprland
  cesse d'y faire dessiner une fenêtre dès qu'un autre espace spécial se montre, et l'application
  s'arrêterait sans un mot.
- **Rien n'est écrit dans la configuration de la personne.** Tout est posé à chaud, redit quand
  elle est rechargée, et retiré à la fin.
- **Le glisser-déposer se fait par Wayland même**, sur la connexion de winit, dans les deux sens.

## Conséquences

- **Ce que ça coûte** : GNOME, KDE et Sway n'ont pas la capture. Une version de Hyprland qui
  changerait son Lua la casserait ; l'erreur se lit alors dans l'accueil, et le banc la montre.
- **Une touche déjà prise n'est pas reprise.** Omarchy donne Impr. écran à son propre outil :
  l'application le dit, et la prend d'elle-même dès que la configuration la libère par
  `hl.unbind("PRINT")`.
- **Pendant la sélection**, l'animation des espaces spéciaux, leur assombrissement et, si besoin,
  le pointeur sont suspendus. La coupure du pavé tactile pendant la frappe l'est aussi : une touche
  tenue compte pour de la frappe, et Espace tenue ne déplacerait la zone qu'à la souris (#241). Un
  pavé que la configuration coupe par son nom, dans `hl.device`, le reste. Une application tuée net à cet instant les laisse ainsi jusqu'au
  prochain `hyprctl reload`.
- **Les tests ne suffisent pas.** Aucun des défauts les plus graves n'était visible dans le code :
  `scripts/banc-linux/verifier.py` ouvre un Hyprland à part, joue les gestes et lit le résultat.
  Il ne tourne pas dans le pipeline, qui n'a pas de carte graphique : il se lance à la main avant
  une version qui touche à la capture sous Linux.
- **Ce qui la remettrait en cause** : un portail qui saurait placer une fenêtre, ou le besoin de la
  capture sur un autre bureau. `app/src/linux/hyprland.rs` est la seule pièce à doubler.
