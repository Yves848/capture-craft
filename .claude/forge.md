# Forge

- **Status:** décidée
- **Server:** gitlab.yg-devworks.com (GitLab auto-hébergé, personnel)
- **Project:** yves/capture-craft — **public** depuis le 2026-11-18 (issue #3). Créé sous le
  nom `yves/yves`, renommé le même jour : l'ancienne URL est redirigée par GitLab, ne plus
  l'écrire
- **CLI:** `glab` — poser `GITLAB_HOST=gitlab.yg-devworks.com` pour toute commande lancée hors du dépôt
- **Review unit:** Merge Request (MR)
- **Auth check:** `glab auth status --hostname gitlab.yg-devworks.com`
- **Detected from:** `git remote get-url origin`

## Conséquences

- Les skills de cycle du kit tagout (`create-issue`, `implement-issue`, `merge-pr`, `auto-dev`)
  sont propres à GitHub et ne fonctionnent pas ici : passer par `forge-cycle`.
- Branche par défaut `main` ; fusion par commit de fusion ; une issue citée par `Closes #N`
  est fermée automatiquement.
- **La branche source n'est pas supprimée à la fusion**, bien que le réglage du projet soit
  coché : il ne vaut que pour une fusion faite dans l'interface. Fusionnée par `forge-cycle`,
  la branche reste sur `origin` — constaté sur les demandes !1 à !4. La supprimer est un
  geste de clôture.
- Aucun label n'existe encore sur le projet : en poser un le crée en silence.
- **Runners** : celui du P720, d'instance (étiquettes `docker`, `linux`), et celui du Mac
  d'Yves, de projet (étiquette `macos`, références protégées seulement), qui ne sert qu'aux
  versions publiées — installé le 2026-11-19, à enregistrer par Yves.
- **Tags `v*` protégés** depuis le 2026-11-19 : seuls les mainteneurs en posent, et un tag
  protégé ne se supprime pas par `git push` — par l'interface ou l'API.
- **Releases** : c'est le pipeline d'un tag `vX.Y.Z` qui les crée (ADR 0015) ; le verbe
  `publier` de `forge-cycle` ne sert pas sur ce projet.
- Le dépôt est public : le code, tout l'historique, les issues, les demandes de fusion et
  leurs commentaires se lisent sans compte. Rien de ce qui s'y écrit n'est privé — ni un
  secret, ni un chemin de machine, ni le texte brut d'une demande. `docs/historique/` est
  écarté par `.gitignore` pour cette raison.
