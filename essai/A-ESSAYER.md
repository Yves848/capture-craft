# Version testable de Capture-Craft

- **Construite depuis :** {{VERSION}}
- **Le :** {{DATE}}

Une version à essayer sur ta machine, pas une version à distribuer : les exécutables ne sont
pas signés pour être distribués.

## Dix gestes

Les mêmes sur le PC et sur le Mac, dans l'ordre d'une journée. Rends le résultat **par système** :
« PC : 1 à 6 bons, 7 échoue », par exemple.

**Avant le premier, quitte la version installée**, depuis le menu de son icône : elle garde le
raccourci et répondrait à la place de celle-ci. Ouvre ensuite l'application de ce dossier.

1. **Lancer, puis capturer.** `Impr. écran` sur le PC, `⇧⌘4` sur le Mac.
   Les écrans se figent, nets, sans rien par-dessus.
2. **Une zone.** Trace-la, `Entrée`, puis colle dans Teams et dans Outlook.
   L'image arrive entière, à sa taille.
3. **Une fenêtre.** `W` ou `Espace`, un clic dessus, `Entrée`, puis colle dans Word.
   Coins arrondis et ombre, rien de la fenêtre d'à côté.
4. **La vignette.** Réglages, **Après la capture** : coche **Montrer la vignette** à la place d'**Annoter
   sur l'écran**. Capture, puis glisse la vignette dans une issue GitLab : l'image s'y dépose.
5. **Annoter.** Le crayon de la vignette, une flèche, un masque, le texte « été, forêt, @, € », puis
   `Ctrl+S` ou `⌘S`. Le `ê` vient de la touche `^` puis `e`, sans lettre perdue ni doublée.
6. **Reprendre.** Dans la bibliothèque, double-clic sur la capture, déplace la flèche, copie, colle.
   La flèche a bougé et le masque est resté.
7. **Lire un texte.** Capture, `T`, trace autour d'un paragraphe, colle.
   Les accents y sont.
8. **Épingler.** Capture une zone, puis la punaise de la barre.
   L'image reste devant les autres fenêtres, à sa place.
9. **Un préréglage.** Réglages, **Préréglages** : zone, puis **Copier l'image**, avec son raccourci.
   Le raccourci capture et copie, sans rien ouvrir.
10. **La mise à jour.** Sur la version *publiée*, pas sur celle-ci : Réglages, **Mises à jour**.
    Elle trouve la suivante, l'installe, et l'outil revient avec tes réglages.

**Sur le Mac, une fois :** dans *Réglages Système › Confidentialité et sécurité › Enregistrement de
l'écran et de l'audio du système*, « Capture-Craft » et « Capture-Craft essai » paraissent côte à
côte, chacun avec son autorisation.

Une fonction sort de l'attente quand elle a été vue **sur les deux systèmes** : la capture, le
presse-papiers, le clavier et les fenêtres y passent par un code différent. Le détail de chaque
fonction, version par version, est dans `essai/NOTES-PAR-VERSION.md`.

## Nouveau dans cette version

Chaque ligne dit sur quel système elle se regarde.

- **PC et Mac : un GIF, puis une vidéo.** Lance une musique ou une vidéo. Capture, `G`, trace une
  région qui bouge, `Entrée`, attends cinq secondes, **Arrêter**. Glisse la carte dans une issue :
  le GIF s'y anime. Recommence avec `V`, puis `S` : le bouton dit **Son du bureau : oui**, et la
  vidéo se lit avec le son, calé sur l'image. Sans `S`, le panneau dit **Muet**. Ni le contour rouge ni le panneau n'y paraissent. Essaie aussi la corbeille du
  panneau : rien ne reste dans **Bibliothèque**, **Enregistrements**. (#317)
- **PC et Mac : le titre d'un guide traduit.** Dans un guide enregistré, **Résultats et
  parcours**, **Versions linguistiques** : saisis le titre en `EN`, **Valider le titre**. Exporte
  en `EN` : le fichier commence par ce titre. Sans lui, **Guides et versions** le dit. (#307)
- **Mac : les boutons de la fenêtre.** Dans l'éditeur, `⌘K`, puis **Studio de présentation**. Le
  titre se lit en entier, sous les boutons rouge, jaune et vert ; la bande qui les porte déplace la
  fenêtre. Même chose pour **Comparer** depuis la bibliothèque. (#308)
- **PC : l'écran figé.** `Impr. écran` devant un tableur ou du code. Le texte reste aussi net que
  juste avant, et rien ne bouge d'un pixel. Il se décalait d'une ligne.
- **PC et Mac : l'arrêt imprévu.** Rien à provoquer. Si l'outil s'arrête tout seul, il revient et
  l'accueil le dit ; joins `incidents.log`, rangé à côté de la configuration.
- **PC et Mac : un nombre à virgule.** Dans **Mesurer**, **Étalonner**, tape `1,5`. Il compte ;
  il était ignoré sans un mot.
- **PC et Mac : une liste.** Ouvre n'importe quelle liste déroulante : le choix courant est blanc sur
  bleu, il se lit.
- **PC et Mac : une très longue capture.** Ouvre dans l'éditeur une capture en défilant de plus de
  10 000 pixels de haut. Elle s'affiche en entier et se parcourt sans à-coup ; elle restait sur une
  roue sans fin.
- **PC et Mac : quitter sans perdre.** Dans la bibliothèque, tape une note dans **Classer** sans
  l'appliquer, puis **Quitter** depuis le menu de l'icône. La bibliothèque passe devant et dit ce
  qui se perdrait. **Fermer sans appliquer** quitte ; **Continuer** reste, et la question revient au
  **Quitter** suivant. Même chose pour un guide dont tu as changé une légende.
- **PC et Mac : fermer une capture en défilant.** Prends deux vues, puis ferme le panneau par sa
  croix. Il demande avant de les jeter ; **Ouvrir dans l'éditeur** les garde.
- **PC et Mac : le direct ne perd plus rien.** **Montrer en direct**, garde deux étapes, puis ferme
  la bibliothèque. Le public passe sur l'écran d'attente, et la fenêtre dit que deux étapes ne sont
  pas enregistrées. La croix de la palette, elle, ne ferme que la palette.
- **PC et Mac : reprendre une longue page.** Pendant une capture en défilant, déplace la fenêtre.
  Le panneau le dit ; **Reprendre** la suit. À 2×, l'image enregistrée garde sa taille à l'écran.
- **PC et Mac : un modèle de visuel.** Studio, onglet **Charte** : enregistre un modèle, duplique-le,
  puis repars de lui. La composition de départ ne change pas.
- **PC et Mac : un bouton recopié.** **Retoucher une copie**, **Fond uni** sur un bouton arrondi avec
  une icône : le fond change, ni ses coins ni son icône.

## Un geste par atelier, quand tu en ouvres un

Ceux-ci demandent un vrai bureau : ni Wine ni un écran simulé n'y répondent. Chacun répond à
plusieurs tickets d'un coup. Même façon de répondre : « PC : 12 bon ».

11. **Une longue page.** Capture, `D`, trace une zone dans un navigateur, **Démarrer**, défile
    lentement, termine. L'image est d'un seul tenant, sans ligne doublée ni perdue. (#129 à #135)
12. **Une procédure.** **Guides et versions**, **Enregistrer une procédure**, trois clics dans une
    application, dont un menu. Trois étapes, chacune avec sa cible encore visible. (#108 à #114)
13. **Une capture à rafraîchir.** Rouvre une capture annotée d'un écran qui a changé,
    **Actualiser la capture**. Les flèches retrouvent leur bouton, ou disent qu'elles hésitent.
    (#97 à #107, #115 à #121)
14. **Une épingle attachée.** Épingle une zone, **Attacher à la fenêtre**, déplace puis réduis cette
    fenêtre. L'épingle suit, se cache, revient. Clique au travers. (#180 à #191)
15. **Une démo courte.** Cinq secondes d'une vraie fenêtre, avec deux clics, puis le GIF et le MP4.
    Couvre la fenêtre pendant la prise : la démo s'arrête et le dit. (#204 à #227, #252)
16. **Montrer en direct.** `Ctrl+Maj+F8` depuis une autre application, dessine, fige, puis ferme la
    fenêtre montrée. Le public voit l'écran d'attente, jamais autre chose. (#228 à #239)
17. **Des données d'exemple.** Une vraie capture avec des noms et des adresses, **Données
    d'exemple**. Rien de personnel n'est oublié ; dis ce qui l'est. (#168 à #179, #243 à #254)
18. **Une copie retouchée.** **Retoucher une copie**, repère les composants, déplace un bouton,
    puis exporte le ticket. (#122 à #128)
19. **Faire relire, puis répercuter.** Avec l'exemple de réservation, ouvre la page produite dans ton
    navigateur, laisse une remarque, reprends-la, puis **Répercuter une correction** sur une copie
    du dossier d'essai `diffusion`. (#255 à #278)
20. **Deux écrans.** Refais 2, 11 et 14 en passant d'un écran à l'autre, de densités différentes.
    Rien ne change de taille ni de place. (#84, #90, #113, #166)
21. **PC : la carte graphique.** Une capture ouverte dans l'éditeur, `Ctrl+Win+Maj+B`. L'écran
    clignote ; l'outil continue, ou revient et l'accueil le dit. (#85)

22. **L'éditeur au clavier.** `Ctrl+K` ou `⌘K`, tape « grouper », `Entrée` ; puis `F10`, `Échap`.
    Ferme et relance : le panneau Objets est resté à sa place. (#160 à #167)

23. **Le profil Confidentiel.** Choisis-le, capture, masque un nom, copie, colle, glisse. Tout part ;
    la bibliothèque n'a rien gardé. (#92 à #96, #140)
24. **Mesurer et présenter.** Pendant la sélection, `C` copie la couleur visée et `M` mesure. Puis
    le Studio, avec `essai/studio.json` : exporte ses images. (#136 à #150)
25. **La bibliothèque.** Modifie une image hors de l'outil, reviens : la vignette suit. Mets une
    capture à la corbeille, restaure-la. (#10, #151 à #159)

## Préparer, une fois

**macOS** — rien à débloquer si la version a été déposée sur le Mac. Deux réglages :

- **le raccourci** : `⇧⌘4` appartient au système. Dans *Réglages Système › Clavier ›
  Raccourcis clavier… › Captures d'écran*, décoche « Enregistrer une image de la zone
  sélectionnée dans un fichier ». La fenêtre d'accueil de Capture-Craft dit si c'est fait ;
  `Réessayer` relit le réglage ;
- **l'enregistrement de l'écran** : à la première capture, macOS le demande. Accorde-le dans
  *Réglages Système › Confidentialité et sécurité › Enregistrement de l'écran et de l'audio
  du système*, puis quitte Capture-Craft et relance-le. La version d'essai s'y appelle
  **« Capture-Craft essai »** : « Capture-Craft » est la version installée dans
  `/Applications`, qui garde sa propre autorisation (ADR 0044).

**Windows**, dans PowerShell, depuis le dossier décompressé :

```powershell
Unblock-File windows\capture-craft.exe, windows\ccraft.exe
```

Puis **le raccourci** : Windows 11 garde `Impr. écran` pour son outil Capture. Dans
*Paramètres › Accessibilité › Clavier*, désactive « Utiliser la touche Impr. écran pour
ouvrir la capture d'écran », puis `Réessayer` dans la fenêtre d'accueil.

## Ce que c'est

**Capture-Craft** — `Capture-Craft.app` sous macOS, `capture-craft.exe` sous Windows : il vit
en tâche de fond, son icône dans la barre des menus (macOS) ou la zone de notification
(Windows, Linux). Le raccourci — `⇧⌘4` sous macOS, `Impr. écran` ailleurs — fige les écrans ;
tu traces une zone, ou tu choisis une fenêtre, et tu l'annotes là où elle est ; `Entrée` la copie et
la range dans la bibliothèque, `Images/Capture-Craft`. Un réglage remet à la place la vignette, dans
un coin : copier, glisser vers une autre application, annoter dans l'éditeur, épingler au-dessus de
tout, fermer. La bibliothèque a sa fenêtre : on y retrouve, cherche, copie,
glisse, annote et jette ses captures ; l'éditeur la porte aussi en tiroir, à gauche. On le
quitte depuis le menu de son icône.

**`ccraft`**, la ligne de commande, sans fenêtre : elle rend un document annoté en image. Elle
sert ici à vérifier que ta machine dessine exactement la même image que celle qui a construit
la version — et c'est elle qu'appelle **le skill** des agents, `skills/capture-craft`.

| Fichier | Ce que c'est |
|---|---|
| `Capture-Craft.app` | Capture-Craft pour macOS 14 ou plus récent, processeur Apple — seulement dans la version déposée sur le Mac, voir plus bas |
| `windows/capture-craft.exe` | Capture-Craft pour Windows 11, processeur Intel ou AMD |
| `linux/capture-craft` | Pour Linux x86_64 ; la capture demande Hyprland, `grim`, et `tesseract` pour le texte |
| `macos/ccraft`, `windows/ccraft.exe`, `linux/ccraft` | La ligne de commande |
| `skills/capture-craft` | Le skill qui apprend à Claude Code à annoter et masquer une capture avec `ccraft` |
| `essai/capture.png`, `essai/capture.json` | Une capture factice — rien de réel — et son document annoté |
| `essai/configuration.json` | Un filigrane tout réglé, fictif lui aussi — texte, liseré, logo, mosaïque inclinée |
| `attendu/aplatie.png` | L'image que donne ce document sur la machine qui a construit la version |
| `attendu/filigranee.png` | La même, avec le filigrane de `essai/configuration.json` |
| `SHA256SUMS` | Les empreintes des exécutables |

Capture-Craft pour macOS ne se construit pas sur la machine de développement : il lie les
bibliothèques d'Apple, qui ne s'emploient que sur un Mac. Il se construit donc sur le Mac, et
y est déposé, dans Téléchargements, avec le reste de cette version.

## Vérifier le rendu

```sh
macos/ccraft rendre essai/capture.json --sortie aplatie.png          # macOS
windows\ccraft.exe rendre essai\capture.json --sortie aplatie.png    # Windows
```

Le JSON affiché doit avoir pour `sha256` :

```
{{EMPREINTE}}
```

Puis le même essai, avec le filigrane d'`essai/configuration.json` :

```sh
macos/ccraft rendre essai/capture.json --filigrane essai/configuration.json --sortie filigranee.png
windows\ccraft.exe rendre essai\capture.json --filigrane essai\configuration.json --sortie filigranee.png
```

Son `sha256` doit être :

```
{{EMPREINTE_FILIGRANE}}
```

Si c'est le cas, ta machine dessine exactement les mêmes pixels que celle qui a construit la
version — annotations, filigrane, puis cadre. `filigranee.png` montre la mosaïque arrêtée
aux coins arrondis de la capture : le dégradé n'en porte pas. Sinon, rends les deux JSON, et
`filigranee.png`.
