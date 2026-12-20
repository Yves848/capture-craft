# 0072 — L’illustration autonome ne reprend aucun pixel de la capture

Le [§ 5.2](../specification.md#5-exigences-qui-ne-se-négocient-pas)
protège les pixels sous les masques. Un SVG qui encapsulerait le PNG et le
couvrirait d’un rectangle dévoilerait l’original à qui retire ce rectangle.

La version 11 du [document](../format-document.md) conserve les règles,
les formes et leur validation dans le fichier privé. Le PNG reste la sortie
des captures. Le seul SVG autorisé est le dessin sur papier uni. On le
reconstruit à partir des mêmes primitives que le PNG autonome. Toute forme
qui touche un masque ou déborde de la zone gardée est supprimée en entier
avant l’écriture. Les seuls éléments admis dans la racine sont des rectangles
et des ellipses opaques. Aucune chaîne saisie, image, police, référence, donnée
OCR ou métadonnée de la capture n’entre dans le dessin. Seuls les masques en
aplat rectangulaire sont représentables. Un cadre, une loupe ou toute autre
annotation impose de choisir le PNG. L’éditeur refuse aussi un SVG qui
omettrait un filigrane ou qui sortirait d’une capture confidentielle.

Un style mémorise uniquement des choix graphiques. Changer de style, modifier
un objet, déplacer une annotation ou recapturer ne vaut jamais validation.
Les traductions d’un guide désignent une image déjà protégée de sa révision.
La diffusion reprend ses octets et conserve les données de travail à part.
