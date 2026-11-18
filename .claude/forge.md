# Forge

- **Status:** décidée
- **Server:** gitlab.yg-devworks.com (GitLab auto-hébergé, personnel)
- **Project:** yves/yves — le dépôt s'appelle `yves` sur la forge, le projet Capture-Craft
- **CLI:** `glab` — poser `GITLAB_HOST=gitlab.yg-devworks.com` pour toute commande lancée hors du dépôt
- **Review unit:** Merge Request (MR)
- **Auth check:** `glab auth status --hostname gitlab.yg-devworks.com`
- **Detected from:** `git remote get-url origin`

## Conséquences

- Les skills de cycle du kit tagout (`create-issue`, `implement-issue`, `merge-pr`, `auto-dev`)
  sont propres à GitHub et ne fonctionnent pas ici : passer par `forge-cycle`.
- Branche par défaut `main` ; fusion par commit de fusion ; la branche source est supprimée à
  la fusion ; une issue citée par `Closes #N` est fermée automatiquement.
- Aucun label n'existe encore sur le projet : en poser un le crée en silence.
