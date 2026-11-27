# ADR 0016 — Le site est fait de pages statiques construites sans dépendance et servies par le Caddy du homelab

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : tout `site/` (issue #12) : la manière dont ses pages sont produites, ce
  qu'elles ont le droit de contenir, où et comment elles sont publiées. La page de
  téléchargement suit l'[ADR 0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md),
  qui dit comment une version se publie.

## Contexte

L'issue #12 demande un site public pour l'outil, en trois parties (présentation, guide,
téléchargement), multilingue dès le départ, et qui donne envie. Quatre faits rétrécissent
l'espace :

- **Le dépôt est un projet Rust dont la garde des licences ne lit que `cargo tree`**
  (`scripts/verifier.sh`, ADR 0003). Une dépendance npm y échapperait sans bruit.
- **Le site sera traduit, et une traduction incomplète ne se voit pas** : la page anglaise
  s'affiche avec un trou, ou avec du français, sans erreur nulle part.
- **Aucun exécutable n'est encore distribué.** Une version se publiera par un tag, dont le
  pipeline crée la release et dépose les archives, téléchargeables sans compte (ADR 0015) ;
  aucun tag n'est posé. Jusque-là, la page de téléchargement n'a pas de fichier à offrir, et
  un lien vers une release qui n'existe pas casserait sans bruit.
- **Le homelab sert déjà un site statique de la même famille** : Lineside, sur le même
  Caddy, avec une release datée, un lien `current` et un bloc de Caddyfile réécrit entre
  deux repères. `yg-devworks.com` n'a pas de joker DNS : chaque sous-domaine demande son
  enregistrement. L'API Pages du projet GitLab répond 404 (vérifié le 2026-11-19) : rien n'y
  est en service.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Gabarits HTML et un dictionnaire JSON par langue, assemblés par `site/construire.mjs` (node seul, aucun paquet) ; servi par le Caddy du homelab** | Les pages sont du HTML lisible tel quel ; une clé absente arrête la construction ; tout se vérifie par `node --test`, sans installation ; la publication reprend un script déjà éprouvé | La syntaxe des gabarits est la nôtre, et tout besoin nouveau s'écrit à la main | **retenue** |
| Un générateur établi (Astro, Eleventy) | Routage par langue, composants, traitement d'images, outil maintenu par d'autres | Un arbre npm de plusieurs centaines de paquets que la garde de l'ADR 0003 ne voit pas ; `npm install` avant toute construction, sur le P720 comme sur le Mac ; un outil dont les mises à jour cassent la construction sans que le site ait changé | écartée : son apport (composants, images) ne sert pas un site de trois pages, et son coût tombe sur la garde des licences |
| Six fichiers HTML écrits à la main, sans construction | Aucun outil du tout | L'en-tête, le pied et la navigation recopiés six fois ; une traduction oubliée ou un lien changé d'un seul côté dérive sans que rien le signale | écartée : c'est l'option la plus tentante, et elle rend invérifiable exactement ce qui casse en silence |
| GitLab Pages, construit par le pipeline | Publication à chaque fusion, sans accès SSH au proxy | Pages n'est pas en service pour le projet ; le pipeline ne tourne que sur le runner du P720 ; les en-têtes de sécurité y sont à éprouver, alors que le Caddy les envoie déjà pour Lineside | écartée : remplace un chemin éprouvé par un chemin à monter |

## Décision

Le site est un ensemble de pages statiques produites par `site/construire.mjs` à partir de
`site/gabarits/` et de `site/langues/<langue>.json`, sans aucun paquet hors de node ; elles
ne portent ni script, ni style, ni gestionnaire d'évènement en ligne, sous la politique de
sécurité de `site/servir.mjs` ; elles sont publiées par `site/deploy/mise-en-ligne.sh` sur
le Caddy du homelab, sous `capture-craft.yg-devworks.com`, et la page de téléchargement ne
lie aucun exécutable tant que `premiereVersion` vaut `null` dans `site/site.json`.

## Conséquences

- **Ce que ça coûte** : le générateur est à nous. Sa syntaxe (`{{t}}`, `{{lien}}`,
  `{{#si}}`, `{{icone}}`) n'est documentée que dans son propre fichier. La politique de
  sécurité interdit l'attribut `style` : le script pose les styles par le CSSOM
  (`style.setProperty`), et un widget tiers (mesure d'audience, vidéo intégrée) exigerait de
  la desserrer. Le moteur de défilement ScrollCraft est copié tel quel sous
  `site/actifs/vendor/` (MIT) : un correctif amont se recopie à la main.
- **Ce que ça ferme** : la publication n'est pas automatique. Elle part d'un poste qui
  atteint le proxy en SSH, refuse un `site/` non commité, et refuse tant que le domaine ne
  résout pas. Le site tombe avec le homelab.
- **Ce que les tests tiennent** (`site/test/`) : mêmes clés dans chaque langue, aucune clé
  qui dort, liens et ancres internes, `hreflang` réciproques, rien en ligne que la politique
  bloquerait, même politique en local et dans le bloc Caddy, aucun lien vers un exécutable
  tant qu'aucune version n'est publiée, et la réécriture du bloc Caddy rejouée sur un
  Caddyfile partagé.
- **Ce qui la remettrait en cause** : un site qui grandit au-delà de pages faites à la main
  (journal, notes de version par version, traductions confiées à d'autres) appellerait un
  vrai générateur, avec sa garde de licences.
- **La première version ouvre la page de téléchargement**, mais rien ne l'y fait
  automatiquement : une fois la release du tag en ligne, `premiereVersion` reçoit le tag et
  le site est republié. C'est une étape de [Publier une version](../publier-une-version.md) ;
  oubliée, le site dirait encore « pas encore publiée » après la sortie.

## Suites

- Poser l'enregistrement DNS de `capture-craft.yg-devworks.com` avant la première
  publication.
- 2026-11-27 (#52) : la refonte retire ScrollCraft. La chaîne de l'accueil s'épingle en CSS
  (`position: sticky`) et suit le défilement par `IntersectionObserver` ; le site ne copie plus
  aucun code tiers.
