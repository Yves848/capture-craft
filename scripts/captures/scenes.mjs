// Ce que montrent les captures de Capture-Craft : quatre captures inventées, dans la langue de
// l'interface. Rien n'y est réel : les adresses sont en .test, les commandes et les montants
// n'existent pas.
//
// Chaque scène a deux listes d'annotations au format du document (docs/format-document.md) :
// `fond` dessine l'image « capturée », que ccraft rend sur un aplat de couleur ; `annotations`
// est ce que l'utilisateur a posé dessus. Les coordonnées sont des pixels de l'image.

const ROUGE = '#e5484d';
const BLEU = '#0090ff';

const aplat = (x, y, largeur, hauteur, fond) =>
  ({ type: 'rectangle', zone: { x, y, largeur, hauteur }, fond });
const cadre = (x, y, largeur, hauteur, couleur, epaisseur) =>
  ({ type: 'rectangle', zone: { x, y, largeur, hauteur }, trace: { couleur, epaisseur } });
const texte = (x, y, texte, taille, couleur, graisse = 'normale') =>
  ({ type: 'texte', position: [x, y], texte, taille, couleur, graisse });
const bulle = (x, y, contenu, pointe, fond) =>
  ({ ...texte(x, y, contenu, 40, '#ffffff', 'grasse'), fond, pointe });
const etape = (numero, centre, couleur) =>
  ({ type: 'etape', numero, centre, taille: 54, forme: 'cercle', couleur });
const fleche = (de, vers, milieu) =>
  ({ type: 'fleche', de, vers, milieu, trace: { couleur: ROUGE, epaisseur: 10 } });
const mosaique = (x, y, largeur, hauteur, graine) => ({
  type: 'masque',
  zone: { x, y, largeur, hauteur },
  motif: { genre: 'mosaique', couleur: '#5a6070', grain: 10, graine },
});

const MOTS = {
  fr: {
    utilisateur: 'camille',
    images: 'Images',
    filigrane: 'Exemple SA\nConfidentiel',
    journal: 'Journal — service-commandes (préproduction)',
    lignes: [
      ['INFO', 'démarrage du service, version 3.4.1'],
      ['INFO', 'connexion à la base', '10.20.30.40:5432'],
      ['WARN', 'réponse lente de l’API facturation (2 400 ms)'],
      ['ERROR', 'délai dépassé : commande n° 48213 non transmise'],
      ['INFO', 'alerte envoyée à', 'exploitation@exemple.test'],
      ['INFO', 'jeton de session :', 'sk_test_4f9a2c7e1b5d'],
    ],
    relancer: 'Relancer la commande',
    perdue: 'Commande perdue ici',
    puis: 'Puis relancer',
    navigateur: 'Navigateur',
    tableur: 'Tableur',
    profil: 'Mon profil',
    champs: [['Nom', 'Camille Exemple'], ['Courriel', 'camille@exemple.test'], ['Ville', 'Liège']],
    enregistrer: 'Enregistrer',
    rien: 'Rien ne se passe',
    ventes: 'Ventes par mois',
    mois: ['juin', 'juil.', 'août', 'sept.', 'oct.', 'nov.'],
    record: 'Le record',
    refus: 'Le fichier n’a pas pu être envoyé',
    raison: 'La connexion a été interrompue. Vérifiez le réseau, puis réessayez.',
    annuler: 'Annuler',
    reessayer: 'Réessayer',
  },
  en: {
    utilisateur: 'sam',
    images: 'Pictures',
    filigrane: 'Example Ltd\nConfidential',
    journal: 'Log — order-service (staging)',
    lignes: [
      ['INFO', 'service started, version 3.4.1'],
      ['INFO', 'connected to database', '10.20.30.40:5432'],
      ['WARN', 'slow response from the billing API (2,400 ms)'],
      ['ERROR', 'timed out: order no. 48213 was not sent'],
      ['INFO', 'alert sent to', 'operations@example.test'],
      ['INFO', 'session token:', 'sk_test_4f9a2c7e1b5d'],
    ],
    relancer: 'Send the order again',
    perdue: 'Order lost here',
    puis: 'Then send it again',
    navigateur: 'Browser',
    tableur: 'Spreadsheet',
    profil: 'My profile',
    champs: [['Name', 'Sam Example'], ['Email', 'sam@example.test'], ['City', 'Bristol']],
    enregistrer: 'Save',
    rien: 'Nothing happens',
    ventes: 'Sales per month',
    mois: ['Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov'],
    record: 'Best month',
    refus: 'The file could not be sent',
    raison: 'The connection was interrupted. Check the network, then try again.',
    annuler: 'Cancel',
    reessayer: 'Try again',
  },
};

export const LANGUES = Object.keys(MOTS);

const COULEURS = { INFO: '#6cb6ff', WARN: '#f0b849', ERROR: '#f0716a' };

function journal(m) {
  const y = (rang) => 200 + rang * 84;
  const secondes = [11, 13, 15, 17, 19, 21];
  return {
    application: 'Terminal',
    fenetre: m.journal,
    date: '2026-12-03T09:02:11+01:00',
    taille: [1920, 1060],
    couleur: '#1e2127',
    fond: [
      aplat(0, 0, 1920, 96, '#343842'),
      texte(60, 28, m.journal, 34, '#dfe2e8', 'grasse'),
      ...m.lignes.flatMap(([niveau, message, secret], rang) => [
        texte(60, y(rang), `14:02:${secondes[rang]}`, 34, '#8b919c'),
        texte(270, y(rang), niveau, 34, COULEURS[niveau], 'grasse'),
        texte(430, y(rang), message, 34, '#dfe2e8'),
        ...(secret ? [texte(860, y(rang), secret, 34, '#dfe2e8')] : []),
      ]),
      aplat(60, 800, 460, 100, '#2ea043'),
      texte(96, 828, m.relancer, 36, '#ffffff', 'grasse'),
    ],
    annotations: [
      mosaique(850, y(1) - 8, 470, 60, 7),
      mosaique(850, y(4) - 8, 470, 60, 11),
      mosaique(850, y(5) - 8, 470, 60, 19),
      cadre(246, y(3) - 14, 1100, 72, ROUGE, 6),
      etape(1, [246, y(3) - 14], ROUGE),
      bulle(1420, 250, m.perdue, [1352, y(3) + 10], ROUGE),
      etape(2, [60, 800], BLEU),
      bulle(660, 826, m.puis, [534, 850], BLEU),
    ],
  };
}

function formulaire(m) {
  return {
    application: m.navigateur,
    fenetre: m.profil,
    date: '2026-12-02T14:31:40+01:00',
    taille: [1600, 1000],
    couleur: '#ffffff',
    fond: [
      aplat(0, 0, 1600, 84, '#eef1f5'),
      texte(120, 150, m.profil, 64, '#14181f', 'grasse'),
      ...m.champs.flatMap(([nom, valeur], rang) => [
        texte(120, 280 + rang * 160, nom, 32, '#5b6472'),
        cadre(120, 328 + rang * 160, 860, 80, '#c3cad5', 3),
        texte(146, 348 + rang * 160, valeur, 34, '#14181f'),
      ]),
      aplat(120, 800, 320, 96, '#1a66e0'),
      texte(156, 826, m.enregistrer, 38, '#ffffff', 'grasse'),
    ],
    annotations: [
      mosaique(136, 500, 480, 56, 3),
      fleche([900, 900], [462, 850], [690, 930]),
      bulle(930, 870, m.rien, [900, 900], ROUGE),
    ],
  };
}

function graphique(m) {
  const hauteurs = [250, 310, 280, 390, 360, 560];
  return {
    application: m.tableur,
    fenetre: m.ventes,
    date: '2026-12-01T10:05:22+01:00',
    taille: [1600, 1000],
    couleur: '#ffffff',
    fond: [
      texte(100, 70, m.ventes, 56, '#14181f', 'grasse'),
      ...hauteurs.flatMap((h, rang) => [
        aplat(130 + rang * 230, 860 - h, 150, h, rang === 5 ? '#1a66e0' : '#9dbdf2'),
        texte(160 + rang * 230, 880, m.mois[rang], 34, '#5b6472'),
      ]),
      aplat(100, 858, 1400, 4, '#14181f'),
    ],
    annotations: [
      fleche([1040, 230], [1260, 320], [1160, 225]),
      texte(690, 200, m.record, 52, ROUGE, 'grasse'),
    ],
    cadre: {
      bord: { genre: 'arrondi', rayon: 18 },
      ombre: { couleur: '#00000052', flou: 36, decalage: [0, 12] },
      marge: 90,
      degrade: { couleurs: ['#6366f1', '#a855f7', '#ec4899'], sens: 'bas-droite' },
    },
  };
}

function dialogue(m) {
  return {
    application: m.navigateur,
    fenetre: m.refus,
    date: '2026-11-28T16:40:05+01:00',
    taille: [1400, 800],
    couleur: '#dfe4ec',
    fond: [
      aplat(120, 160, 1160, 480, '#ffffff'),
      texte(180, 220, m.refus, 48, '#14181f', 'grasse'),
      texte(180, 320, m.raison, 30, '#5b6472'),
      cadre(740, 500, 220, 84, '#c3cad5', 3),
      texte(786, 522, m.annuler, 34, '#14181f'),
      aplat(990, 500, 230, 84, '#1a66e0'),
      texte(1020, 522, m.reessayer, 34, '#ffffff', 'grasse'),
    ],
    annotations: [cadre(970, 480, 270, 124, ROUGE, 8), etape(1, [970, 480], ROUGE)],
  };
}

/** Les scènes d'une langue. La première est celle que montre l'éditeur. */
export function scenes(langue) {
  const m = MOTS[langue];
  return [journal(m), formulaire(m), graphique(m), dialogue(m)];
}

/** Chez qui les captures sont censées être prises : son nom, et celui de son dossier d'images. */
export const personne = (langue) => ({ nom: MOTS[langue].utilisateur, images: MOTS[langue].images });

/** La configuration que montrent les réglages : un filigrane, posé à l'enregistrement. */
export const configuration = (langue) => ({
  format: 'capture-craft/configuration',
  version: 1,
  filigrane: {
    a_la_copie: false,
    a_l_enregistrement: true,
    dessin: {
      texte: MOTS[langue].filigrane,
      graisse: 'grasse',
      couleur: '#1a66e0',
      opacite: 35,
      hauteur: { type: 'relative', pourcent: 7 },
      angle: -30,
      disposition: { type: 'mosaique', ecart: 6 },
    },
  },
});
