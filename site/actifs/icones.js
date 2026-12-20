/* Les icônes de Capture-Craft, pour le site.
   Une transcription de app/src/icones.rs (ADR 0009) : même grille de 20 unités, même trait
   de 1,5, mêmes gestes. `t`, de 0 à 1, est l'avancement du survol ; à 0 l'icône est
   immobile. La construction du site s'en sert pour écrire chaque icône au repos dans la
   page ; site.js la redessine pendant le survol.
   Si une icône change dans l'application, elle change ici : le test du site compare les
   noms des deux listes. */
(function (racine) {
  'use strict';

  var TRAIT = 1.5;
  var PI = Math.PI, TAU = Math.PI * 2;
  var lerp = function (a, b, t) { return a + (b - a) * t; };
  var n = function (x) { return Math.round(x * 100) / 100; };

  function decaler(points, d) { return points.map(function (p) { return [p[0] + d[0], p[1] + d[1]]; }); }
  function tourner(points, c, angle) {
    var s = Math.sin(angle), co = Math.cos(angle);
    return points.map(function (p) {
      var dx = p[0] - c[0], dy = p[1] - c[1];
      return [c[0] + dx * co - dy * s, c[1] + dx * s + dy * co];
    });
  }
  function arc(c, r, de, a, pas) {
    var pts = [];
    for (var i = 0; i <= pas; i++) {
      var ang = lerp(de, a, i / pas);
      pts.push([c[0] + r * Math.cos(ang), c[1] + r * Math.sin(ang)]);
    }
    return pts;
  }

  // --- le pinceau : chaque appel ajoute un élément SVG ----------------------------------
  function Pinceau() { this.parts = []; }
  Pinceau.prototype.trait = function (pts, e, alpha) {
    this.parts.push('<polyline points="' + pts.map(function (p) { return n(p[0]) + ',' + n(p[1]); }).join(' ') +
      '" stroke-width="' + (e || TRAIT) + '"' + opacite('stroke', alpha) + ' fill="none"/>');
  };
  Pinceau.prototype.fermee = function (pts, e) {
    this.parts.push('<polygon points="' + pts.map(function (p) { return n(p[0]) + ',' + n(p[1]); }).join(' ') +
      '" stroke-width="' + (e || TRAIT) + '" fill="none"/>');
  };
  Pinceau.prototype.rect = function (a, b, r, fond, e, alpha) {
    this.parts.push('<rect x="' + n(a[0]) + '" y="' + n(a[1]) + '" width="' + n(b[0] - a[0]) + '" height="' + n(b[1] - a[1]) +
      '" rx="' + n(r) + '" stroke-width="' + (e || TRAIT) + '"' + opacite('stroke', alpha) +
      (fond ? ' class="fond"' : ' fill="none"') + '/>');
  };
  Pinceau.prototype.plein = function (a, b, r, alpha, couleur) {
    this.parts.push('<rect x="' + n(a[0]) + '" y="' + n(a[1]) + '" width="' + n(b[0] - a[0]) + '" height="' + n(b[1] - a[1]) +
      '" rx="' + n(r) + '" stroke="none" fill="' + (couleur || 'currentColor') + '"' + opacite('fill', alpha) + '/>');
  };
  Pinceau.prototype.disque = function (c, r, alpha) {
    this.parts.push('<circle cx="' + n(c[0]) + '" cy="' + n(c[1]) + '" r="' + n(r) + '" stroke="none" fill="currentColor"' + opacite('fill', alpha) + '/>');
  };
  Pinceau.prototype.cercle = function (c, r, alpha) {
    this.parts.push('<circle cx="' + n(c[0]) + '" cy="' + n(c[1]) + '" r="' + n(r) + '" stroke-width="' + TRAIT + '" fill="none"' + opacite('stroke', alpha) + '/>');
  };
  /* Un trait pointillé, refermé si `ferme` : des tirets de 2 unités, des vides de 1,6, comme
     le bord d'une sélection. */
  Pinceau.prototype.pointilles = function (pts, ferme) {
    this.parts.push('<' + (ferme ? 'polygon' : 'polyline') + ' points="' +
      pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') +
      '" stroke-width="' + n(TRAIT * 0.85) + '" stroke-dasharray="2 1.6" stroke-linecap="butt" fill="none"/>');
  };
  Pinceau.prototype.polygone = function (pts, alpha) {
    this.parts.push('<polygon points="' + pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') +
      '" stroke="none" fill="currentColor"' + opacite('fill', alpha) + '/>');
  };
  /* Un disque de la couleur du fond : il perce ce qui est dessous. */
  Pinceau.prototype.trou = function (c, r) {
    this.parts.push('<circle cx="' + n(c[0]) + '" cy="' + n(c[1]) + '" r="' + n(r) + '" stroke="none" class="fond"/>');
  };
  Pinceau.prototype.evide = function (pts, e) {
    this.parts.push('<polyline class="evide" points="' + pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') +
      '" stroke-width="' + e + '" fill="none"/>');
  };
  function opacite(quoi, alpha) {
    return alpha === undefined || alpha >= 0.999 ? '' : ' ' + quoi + '-opacity="' + n(Math.max(0, Math.min(1, alpha))) + '"';
  }

  // --- les outils ----------------------------------------------------------------------
  var dessins = {
    images: function (p) {
      p.rect([3.2, 3.2], [13.8, 13.8], 2.4);
      p.trait([[6.4, 16.6], [13.6, 16.6], [15.6, 15.8], [16.6, 13.8], [16.6, 6.4]]);
      p.trait([[4, 12.8], [7.4, 9.6], [9.4, 9.6], [13, 12.8]]);
      p.disque([10.7, 6.4], 1);
    },
    dossier: function (p) {
      p.fermee([[3, 5.4], [4, 4.4], [8, 4.4], [9.8, 6.4], [16, 6.4], [17, 7.4], [17, 14.6], [16, 15.6], [4, 15.6], [3, 14.6]]);
      p.trait([[3.2, 8.8], [8.2, 8.8], [9.8, 6.6]]);
    },
    archive: function (p) {
      p.rect([3, 4], [17, 7.6], 1.2);
      p.trait([[4.2, 7.8], [4.2, 14.4], [5.6, 16], [14.4, 16], [15.8, 14.4], [15.8, 7.8]]);
      p.trait([[8.4, 10.6], [11.6, 10.6]]);
    },
    regles: function (p) {
      p.rect([6.6, 2.8], [13.4, 17.2], 1.6);
      [6, 8.7, 11.4, 14].forEach(function (y, i) { p.trait([[i % 2 ? 9.4 : 10.4, y], [13, y]]); });
    },
    grille: function (p) {
      [[3.2, 3.2], [11.2, 3.2], [3.2, 11.2], [11.2, 11.2]].forEach(function (a) {
        p.rect(a, [a[0] + 5.6, a[1] + 5.6], 1.4);
      });
    },
    aimant: function (p) {
      p.cercle([10, 10], 7.2);
      p.cercle([10, 10], 4.1);
      p.disque([10, 10], 1.5);
    },
    selection: function (p, t) {
      var e = -0.6 * t;
      p.trait(decaler([[7, 5], [7, 16.6], [9.9, 13.9], [12, 18.2], [14.1, 17.2], [12, 12.9], [15.8, 12.7], [7, 5]], [e, e]));
      if (t > 0.01) {
        var pointe = [7 + e, 5 + e];
        [PI, 1.25 * PI, 1.5 * PI].forEach(function (a) {
          var c = Math.cos(a), s = Math.sin(a), d = 1.6, b = d + 1.9 * t;
          p.trait([[pointe[0] + c * d, pointe[1] + s * d], [pointe[0] + c * b, pointe[1] + s * b]], 1.3, t);
        });
      }
    },
    fleche: function (p, t) {
      var q = [4.5, 15.5], pt = [lerp(14.2, 15.9, t), lerp(5.8, 4.1, t)], bras = 5.6;
      p.trait([q, pt]);
      p.trait([[pt[0] - bras, pt[1]], pt, [pt[0], pt[1] + bras]]);
    },
    ligne: function (p, t) {
      var a = [4.5, 15.5], b = [15.5, 4.5], r = 2.1 * t, d = Math.SQRT1_2;
      p.trait([[a[0] + d * r, a[1] - d * r], [b[0] - d * r, b[1] + d * r]]);
      if (t > 0.01) { p.cercle(a, r, t); p.cercle(b, r, t); }
    },
    rectangle: function (p, t) {
      var c = [lerp(16, 17.2, t), lerp(14.5, 15.8, t)];
      p.rect([3.8, 5.2], c, 2);
      if (t > 0.01) { var k = 1.5 * t; p.plein([c[0] - k, c[1] - k], [c[0] + k, c[1] + k], 0.6, t); }
    },
    ellipse: function (p, t) {
      var ang = -0.32 * t, rx = lerp(7.2, 7.4, t), ry = lerp(5, 5.2, t), s = Math.sin(ang), c = Math.cos(ang), pts = [];
      for (var i = 0; i < 48; i++) {
        var a = TAU * i / 48, x = rx * Math.cos(a), y = ry * Math.sin(a);
        pts.push([10 + x * c - y * s, 10 + x * s + y * c]);
      }
      p.fermee(pts);
    },
    crayon: function (p, t) {
      var l = [0.5 * t, -0.9 * t];
      p.trait(decaler([[4, 16], [5.1, 12.1], [13.2, 4], [16, 6.8], [7.9, 14.9], [4, 16]], l));
      p.trait(decaler([[5.1, 12.1], [7.9, 14.9]], l));
      p.trait(decaler([[11.1, 6.1], [13.9, 8.9]], l));
      if (t > 0.01) {
        var lg = 9 * t, onde = [];
        for (var i = 0; i <= 24; i++) { var x = lg * i / 24; onde.push([4.4 + x, 18.2 - 0.9 * Math.sin(x * 1.6)]); }
        p.trait(onde, 1.3);
      }
    },
    surligneur: function (p, t) {
      var e = lerp(0.42, 1, t);
      p.plein([3, 15.4], [3 + 14 * e, 18.4], 0.8, 0.38);
      p.trait([[5.3, 8.8], [11.7, 2.4], [15.6, 6.3], [9.2, 12.7], [5.3, 8.8]]);
      p.trait([[5.3, 8.8], [4.4, 11.7], [6.4, 13.6], [9.2, 12.7]]);
      p.trait([[10.2, 3.9], [14.1, 7.8]], 1.2);
    },
    texte: function (p, t) {
      var dx = -1.6 * t;
      p.trait(decaler([[4.6, 6.2], [4.6, 4.4], [15.4, 4.4], [15.4, 6.2]], [dx, 0]));
      p.trait(decaler([[10, 4.4], [10, 15.8]], [dx, 0]));
      p.trait(decaler([[7.8, 15.8], [12.2, 15.8]], [dx, 0]));
      if (t > 0.01) p.trait([[16.6, 9], [16.6, 16.4]], 1.3, t);
    },
    /* L'outil bulle (issue #46) : une bulle ovale à la queue courbe ; au survol, trois points
       s'y écrivent l'un après l'autre. */
    phylactere: function (p, t) {
      var c = [10.6, 8.6], rx = 7, ry = 5.2, pointe = [4.2, 17.4];
      var de = 2.05, a = 2.05 + TAU - 0.62, pts = [], i, u;
      for (i = 0; i <= 40; i++) {
        var ang = lerp(de, a, i / 40);
        pts.push([c[0] + rx * Math.cos(ang), c[1] + ry * Math.sin(ang)]);
      }
      var fin = pts[pts.length - 1], debut = pts[0];
      for (i = 1; i <= 6; i++) { u = i / 6; pts.push([lerp(fin[0], pointe[0], u) + 0.6 * u * (1 - u), lerp(fin[1], pointe[1], u)]); }
      for (i = 1; i < 6; i++) { u = i / 6; pts.push([lerp(pointe[0], debut[0], u) + 0.6 * u * (1 - u), lerp(pointe[1], debut[1], u)]); }
      p.fermee(pts);
      [7.4, 10.6, 13.8].forEach(function (x, k) {
        var apparition = Math.min(1, Math.max(0, t * 3 - k));
        if (apparition > 0) p.disque([x, 8.6], 0.95 * apparition);
      });
    },
    /* Les styles de la flèche et du texte (issue #43) : immobiles, comme dans l'application. */
    flechepleine: function (p) {
      p.trait([[2, 10], [12, 10]]);
      p.polygone([[11, 5.2], [18.5, 10], [11, 14.8]]);
    },
    flecheeffilee: function (p) {
      p.polygone([[2, 10], [12, 7.7], [12, 12.3]]);
      p.polygone([[11, 5.2], [18.5, 10], [11, 14.8]]);
    },
    /* Les styles de flèche de CleanShot (issue #75) : Fancy, l'élégante, creusée en deux
       triangles ; Curved et Double, un arc et une pointe ouverte à un bout ou aux deux. */
    flecheelegante: function (p) {
      p.polygone([[2, 10], [13, 8.9], [13, 11.1]]);
      p.polygone([[18.5, 10], [10.6, 5], [12.6, 10]]);
      p.polygone([[18.5, 10], [12.6, 10], [10.6, 15]]);
    },
    flecheenarc: function (p) { flecheEnArc(p, false); },
    flecheenarcdouble: function (p) { flecheEnArc(p, true); },
    flechecourbe: function (p) {
      var de = [4, 15.5], c = [5, 5], vers = [15.8, 6], pts = [];
      for (var i = 0; i <= 16; i++) {
        var v = i / 16, u = 1 - v;
        pts.push([u * u * de[0] + 2 * u * v * c[0] + v * v * vers[0], u * u * de[1] + 2 * u * v * c[1] + v * v * vers[1]]);
      }
      p.trait(pts);
      // La pointe suit la tangente au bout, qui va du contrôle à `vers`.
      var dx = vers[0] - c[0], dy = vers[1] - c[1], l = Math.sqrt(dx * dx + dy * dy), ux = dx / l, uy = dy / l;
      var bras = 4.2, ecart = 3.2, base = [vers[0] - ux * bras, vers[1] - uy * bras];
      p.trait([[base[0] - uy * ecart, base[1] + ux * ecart], vers, [base[0] + uy * ecart, base[1] - ux * ecart]]);
    },
    doublepointe: function (p) {
      var a = [4.5, 15.5], b = [15.5, 4.5], bras = 5;
      p.trait([a, b]);
      p.trait([[b[0] - bras, b[1]], b, [b[0], b[1] + bras]]);
      p.trait([[a[0] + bras, a[1]], a, [a[0], a[1] - bras]]);
    },
    textecontour: function (p) { lettreT(p, true, false); },
    textesimple: function (p) { lettreT(p, false, false); },
    texteencadre: function (p) { lettreT(p, true, true); },
    /* La bulle : un texte encadré dont le fond pointe, en bas à gauche. */
    textebulle: function (p) {
      p.plein([2.6, 2.6], [17.4, 13.4], 3);
      p.polygone([[5.2, 12.6], [10, 12.6], [4.4, 17.6]]);
      p.evide([[6.6, 5.8], [13.4, 5.8]], TRAIT);
      p.evide([[10, 5.8], [10, 10.6]], TRAIT);
    },
    /* Le projecteur : une image voilée, percée d'une tache claire qui glisse au survol. */
    projecteur: function (p, t) {
      p.plein([2.6, 3.6], [17.4, 16.4], 2, 0.55);
      var c = [8.2 + 3.4 * t, 10 - 0.6 * t], r = 3.6 + 0.5 * t;
      p.trou(c, r);
      p.cercle(c, r);
    },
    /* La loupe : un petit détail relié à la lentille qui le montre en grand ; elle grossit
       au survol. */
    loupe: function (p, t) {
      p.rect([3.2, 12.6], [7.4, 16.8], 0.6, false);
      var r = 4.9 + 0.7 * t, c = [12.4, 7.6], d = Math.SQRT1_2, demi = 1.9 + 0.5 * t;
      p.trait([[7.4, 12.6], [c[0] - r * d, c[1] + r * d]], 1.1, 0.6);
      p.trou(c, r);
      p.cercle(c, r);
      p.plein([c[0] - demi, c[1] - demi], [c[0] + demi, c[1] + demi], 0.6, 0.75);
    },
    /* Le thème (issue #64) : une palette de peintre, immobile — son ovale, le trou du pouce,
       trois couleurs. */
    theme: function (p) {
      var pts = [];
      for (var i = 0; i < 48; i++) {
        var a = i / 48 * TAU;
        pts.push([10 + 7.6 * Math.cos(a), 10 + 6.4 * Math.sin(a)]);
      }
      p.fermee(pts);
      p.cercle([12.6, 13], 1.5);
      [[6.2, 9.4], [8.4, 6.4], [12.2, 6.2]].forEach(function (c) { p.disque(c, 1.3); });
    },
    /* Le tampon : un sceau qui descend frapper sa marque au survol ; l'empreinte fonce. */
    tampon: function (p, t) {
      var d = 1.6 * t;
      p.cercle([10, 4.2 + d], 2.2);
      p.fermee([[8.6, 6.4 + d], [11.4, 6.4 + d], [12.4, 9.6 + d], [7.6, 9.6 + d]]);
      p.rect([4.2, 9.6 + d], [15.8, 12.6 + d], 1, false);
      p.trait([[4.6, 16.4], [15.4, 16.4]], 1.4, 0.35 + 0.65 * t);
    },
    masque: function (p, t) {
      var repos = [0.85, 0.30, 0.62, 0.22, 0.75, 0.40, 0.55, 0.26, 0.90];
      var survol = [0.30, 0.80, 0.36, 0.70, 0.24, 0.86, 0.32, 0.78, 0.46];
      var x0 = 4.3, cote = 11.4 / 3;
      for (var i = 0; i < 9; i++) {
        var d = [x0 + (i % 3) * cote, x0 + Math.floor(i / 3) * cote];
        p.plein(d, [d[0] + cote, d[1] + cote], 0, lerp(repos[i], survol[i], t));
      }
      p.rect([3.6, 3.6], [16.4, 16.4], 1.6);
    },
    /* Le masquage assisté (issue #62) : deux lignes de texte, un mot sous six carreaux de
       mosaïque, et une étincelle qui grandit au survol. */
    masquageassiste: function (p, t) {
      p.trait([[3, 6], [11, 6]]);
      p.trait([[3, 13], [5.6, 13]]);
      var repos = [0.85, 0.32, 0.66, 0.30, 0.80, 0.46];
      var survol = [0.34, 0.82, 0.30, 0.78, 0.38, 0.86];
      var x0 = 7.5, y0 = 9.5, l = 10 / 3, h = 7 / 2;
      for (var i = 0; i < 6; i++) {
        var d = [x0 + (i % 3) * l, y0 + Math.floor(i / 3) * h];
        p.plein(d, [d[0] + l, d[1] + h], 0, lerp(repos[i], survol[i], t));
      }
      var r = 2.6 + 0.8 * t, e = 0.3 * r, c = [15.6, 4.4];
      p.polygone([[c[0], c[1] - r], [c[0] + e, c[1]], [c[0], c[1] + r], [c[0] - e, c[1]]]);
      p.polygone([[c[0] - r, c[1]], [c[0], c[1] - e], [c[0] + r, c[1]], [c[0], c[1] + e]]);
    },
    numero: function (p, t) {
      p.cercle([10, 10], 7.4);
      var h = 6.4, monte = 1.2 * t;
      var a = Math.max(0, Math.min(1, 1.5 - 2 * t)), b = Math.max(0, Math.min(1, 2 * t - 0.5));
      if (a > 0) un(p, [10, 10 - monte], h, a);
      if (b > 0) deux(p, [10, 10 + 1.2 - monte], h, b);
    },
    // --- le fichier et l'historique ---
    ouvrir: function (p, t) {
      p.trait([[2.6, 15.6], [2.6, 4.9], [7.3, 4.9], [8.9, 6.6], [15.4, 6.6], [15.4, 8.8]]);
      var o = 1.7 * t;
      p.trait([[2.6, 15.6], [4.7 + 0.6 * t, 9 + o], [17.6 + 0.5 * t, 9 + o], [15.4, 15.6], [2.6, 15.6]]);
    },
    enregistrer: function (p, t) { bac(p, t, false); },
    exporter: function (p, t) { bac(p, t, true); },
    annuler: function (p, t) { demiTour(p, t, false); },
    retablir: function (p, t) { demiTour(p, t, true); },
    copier: function (p, t) {
      var a = -0.6 * t, b = 0.8 * t;
      p.rect([3.4 + a, 3.4 + a], [12.2 + a, 12.2 + a], 2);
      p.rect([7.6 + b, 7.6 + b], [16.6 + b, 16.6 + b], 2, true);
    },
    copieretfermer: function (p) {
      dessins.copier(p, 0);
      p.trait([[10.2, 10.2], [14.2, 14.2]], 1.4);
      p.trait([[10.2, 14.2], [14.2, 10.2]], 1.4);
    },
    supprimer: function (p, t) {
      var ang = -0.22 * t, ch = [3.6, 6];
      p.trait(tourner(decaler([[3.6, 6], [16.4, 6]], [0, -0.6 * t]), ch, ang));
      p.trait(tourner(decaler([[7.6, 6], [7.6, 3.9], [12.4, 3.9], [12.4, 6]], [0, -0.6 * t]), ch, ang));
      p.trait([[5.1, 6], [6, 16.4], [14, 16.4], [14.9, 6]]);
      p.trait([[8.5, 9], [8.7, 13.6]], 1.3);
      p.trait([[11.5, 9], [11.3, 13.6]], 1.3);
    },
    image: function (p, t) {
      p.rect([2.6, 4], [17.4, 16], 2.2);
      p.disque([13.3, 8 - 0.9 * t], 1.5);
      p.trait([[2.9, 14.6], [7.4, 9.8], [11.2, 13.6], [12.8, 12], [17.1, 15.8]]);
    },
    viseur: function (p, t) {
      var r = t, a = 3.5 + r, b = 16.5 - r, bras = 4.5;
      [[a, 1], [b, -1]].forEach(function (X) {
        [[a, 1], [b, -1]].forEach(function (Y) {
          p.trait([[X[0] + X[1] * bras, Y[0]], [X[0], Y[0]], [X[0], Y[0] + Y[1] * bras]]);
        });
      });
      if (t > 0.01) p.disque([10, 10], t);
    },
    fenetre: function (p, t) {
      p.rect([3.5, 4.5], [16.5, 15.5], 2.2);
      p.trait([[3.5, 7.8], [16.5, 7.8]], 1.1);
      [5.6, 7.6, 9.6].forEach(function (x) { p.disque([x, 6.15], 0.55); });
      if (t > 0) { var e = 1.6 * t; p.rect([3.5 - e, 4.5 - e], [16.5 + e, 15.5 + e], 2.2 + e, false, 0.9, t); }
    },
    ecran: function (p, t) {
      if (t > 0) p.plein([4.3, 5.3], [15.7, 11.7], 0.8, 0.45 * t);
      p.rect([2.5, 3.5], [17.5, 13.5], 1.8);
      p.trait([[10, 13.5], [10, 16.5]]);
      p.trait([[6.5, 16.5], [13.5, 16.5]]);
    },
    glisser: function (p, t) {
      var d = t;
      p.rect([2.8 + d, 2.8 + d], [12.6 + d, 10.4 + d], 1.8);
      var pt = decaler([[9.6, 8.6], [9.6, 17], [11.9, 14.9], [13.5, 18], [15, 17.3], [13.5, 14.3], [16.6, 14], [9.6, 8.6]], [d * 0.6, d * 0.6]);
      p.parts.push('<polygon class="fond" stroke="none" points="' + pt.slice(0, 7).map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') + '"/>');
      p.trait(pt, 1.3);
    },
    epingle: function (p, t) {
      var d = 1.5 * t;
      p.trait([[7.6, 3.6 + d], [12.4, 3.6 + d], [12, 8 + d], [14.8, 11 + d], [5.2, 11 + d], [8, 8 + d], [7.6, 3.6 + d]]);
      p.trait([[10, 11 + d], [10, 17]]);
    },
    fermer: function (p, t) {
      var ang = PI / 4 * t;
      p.trait(tourner([[5.5, 5.5], [14.5, 14.5]], [10, 10], ang));
      p.trait(tourner([[14.5, 5.5], [5.5, 14.5]], [10, 10], ang));
    },
    chercher: function (p) {
      p.cercle([8.6, 8.6], 5.2);
      p.trait([[12.4, 12.4], [16.6, 16.6]], TRAIT + 0.3);
    },
    tiroir: function (p, t) {
      p.rect([2.6, 4], [17.4, 16], 2.2);
      var bord = 7.6 + 1.4 * t;
      p.trait([[bord, 4], [bord, 16]]);
      [7.4, 10.2].forEach(function (y) { p.trait([[4.7, y], [bord - 2.1, y]]); });
    },
    reglages: function (p, t) {
      // Trois glissières, chacune son bouton ; au survol, les boutons changent de place.
      [[5, 13, 7], [10, 7, 12.5], [15, 11, 8]].forEach(function (g) {
        p.trait([[3.5, g[0]], [16.5, g[0]]]);
        var x = lerp(g[1], g[2], t);
        p.parts.push('<circle class="fond" cx="' + n(x) + '" cy="' + n(g[0]) + '" r="2.4" stroke="none"/>');
        p.cercle([x, g[0]], 2.4);
      });
    },
    alerte: function (p) {
      p.cercle([10, 10], 7.6);
      p.trait([[10, 6.2], [10, 10.8]]);
      p.disque([10, 13.9], 1);
    },
    coche: function (p) { p.trait([[4.5, 10.5], [8.3, 14.3], [15.5, 6.2]]); },
    etaperonde: function (p) { p.disque([10, 10], 7.2); un(p, [10, 10], 7, 1, true); },
    etapecarree: function (p) { p.plein([3, 3], [17, 17], 3.2); un(p, [10, 10], 7, 1, true); },
    moins: function (p, t) { p.trait([[5 + 0.8 * t, 10], [15 - 0.8 * t, 10]]); },
    plus: function (p, t) {
      var bras = 5 + 0.8 * t;
      p.trait([[10 - bras, 10], [10 + bras, 10]]);
      p.trait([[10, 10 - bras], [10, 10 + bras]]);
    },
    // --- le cadre (issue #18) : l'outil, ses styles et leurs options ---
    cadre: function (p, t) {
      var e = 0.9 * t;
      p.rect([3.6 - e, 3.6 - e], [16.4 + e, 16.4 + e], 1.6);
      p.rect([6.9, 6.9], [13.1, 13.1], 0.6);
    },
    rogner: function (p, t) {
      var e = 1.1 * t;
      p.trait([[5.8 + e, 2.4], [5.8 + e, 14.2 - e], [17.6, 14.2 - e]]);
      p.trait([[2.4, 5.8 + e], [14.2 - e, 5.8 + e], [14.2 - e, 17.6]]);
    },
    sanscadre: function (p) {
      p.rect([4.6, 4.6], [15.4, 15.4], 1.4);
      p.trait([[3.4, 16.6], [16.6, 3.4]]);
    },
    filet: function (p) {
      p.plein([5.4, 5.4], [14.6, 14.6], 0.8, 0.35);
      p.rect([4, 4], [16, 16], 2, false, 2.2);
    },
    ombre: function (p) {
      p.plein([6.2, 6.8], [17.4, 17.6], 2.4, 0.4);
      p.rect([3, 3], [14.2, 14.2], 2, true);
    },
    dechire: function (p) {
      p.trait([[4, 12.6], [4, 4], [16, 4], [16, 12.6], [14, 15.4], [12, 12.4], [10, 15.4], [8, 12.4], [6, 15.4], [4, 12.6]]);
    },
    relief: function (p) { relief(p, false); },
    creux: function (p) { relief(p, true); },
    passepartout: function (p) {
      p.plein([3, 3], [17, 17], 1.6, 0.4);
      p.rect([6.8, 6.8], [13.2, 13.2], 0.6, true);
    },
    /* Une capture sur un fond dégradé : des bandes en biais, arrêtées avant le coin. */
    fond: function (p) {
      p.plein([2.6, 2.6], [17.4, 17.4], 2.6, 0.25);
      p.polygone([[17.4, 6.2], [17.4, 14.8], [14.8, 17.4], [6.2, 17.4]], 0.3);
      p.polygone([[17.4, 11.8], [17.4, 14.8], [14.8, 17.4], [11.8, 17.4]], 0.4);
      p.rect([6.4, 6.4], [13.6, 13.6], 1, true);
    },
    coins: function (p) {
      p.trait([[4.2, 16.4]].concat(arc([10.2, 10.2], 6, PI, 1.5 * PI, 12), [[16.4, 4.2]]));
    },
    fondblanc: function (p) {
      p.plein([3.4, 3.4], [16.6, 16.6], 1.6, 1, '#fff');
      p.rect([3.4, 3.4], [16.6, 16.6], 1.6);
      p.rect([7.4, 7.4], [12.6, 12.6], 0.4, false, 1.1);
    },
    aplat: function (p) { p.rect([3.6, 3.6], [16.4, 16.4], 1.6, false); p.plein([3.6, 3.6], [16.4, 16.4], 1.6, 1, '#000'); },
    /* La pixelisation : seize carreaux dont les teintes gardent une forme floue. */
    pixelisation: function (p) {
      var teintes = [0.20, 0.42, 0.48, 0.24, 0.44, 0.90, 0.82, 0.46, 0.40, 0.78, 0.94, 0.50, 0.18, 0.36, 0.44, 0.22];
      var x0 = 3.6, cote = 12.8 / 4;
      teintes.forEach(function (alpha, i) {
        var debut = [x0 + (i % 4) * cote, x0 + Math.floor(i / 4) * cote];
        p.plein(debut, [debut[0] + cote, debut[1] + cote], 0, alpha);
      });
      p.rect([3.6, 3.6], [16.4, 16.4], 1.6);
    },
    /* Les formes d'une zone de masque ou de sélection, en pointillé. */
    zonerectangle: function (p) { p.pointilles([[3.4, 4.6], [16.6, 4.6], [16.6, 15.4], [3.4, 15.4]], true); },
    zoneellipse: function (p) { p.pointilles(arc([10, 10], 6.8, 0, TAU, 48), false); },
    zonelasso: function (p) {
      var sommets = [[4, 6], [11.6, 3.6], [16.4, 9], [12.4, 16.2], [5.2, 13.6]];
      p.pointilles(sommets, true);
      sommets.forEach(function (s) { p.disque(s, 1.3); });
    },
    zonelibre: function (p) {
      var pts = [];
      for (var i = 0; i <= 60; i++) {
        var a = i / 60 * TAU;
        var r = 6 + 0.9 * Math.sin(3 * a) + 0.5 * Math.cos(5 * a + 1);
        pts.push([10 + r * Math.cos(a), 10 + 0.92 * r * Math.sin(a)]);
      }
      p.pointilles(pts, false);
    }
  };

  /* Un cadre en biseau : l'ombre en bas et à droite s'il est saillant, en haut et à gauche
     s'il est en creux. */
  function relief(p, creux) {
    var a = 3.4, b = 16.6, c = 7.6, d = 12.4;
    var bandes = creux
      ? [[[a, a], [b, a], [d, c], [c, c]], [[a, a], [c, c], [c, d], [a, b]]]
      : [[[a, b], [c, d], [d, d], [b, b]], [[b, a], [b, b], [d, d], [d, c]]];
    bandes.forEach(function (pts) {
      p.parts.push('<polygon stroke="none" fill="currentColor" fill-opacity="0.45" points="' +
        pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') + '"/>');
    });
    p.rect([a, a], [b, b], 0.6);
    p.rect([c, c], [d, d], 0.4);
    [[[a, a], [c, c]], [[b, a], [d, c]], [[a, b], [c, d]], [[b, b], [d, d]]].forEach(function (s) {
      p.trait(s, 1.1);
    });
  }

  function bac(p, t, sortir) {
    p.trait([[3.4, 11.8], [3.4, 15.8], [16.6, 15.8], [16.6, 11.8]]);
    var d;
    if (sortir) {
      d = -1.6 * t;
      p.trait([[10, 12.6 + d], [10, 3.4 + d]]);
      p.trait([[6.6, 6.8 + d], [10, 3.4 + d], [13.4, 6.8 + d]]);
    } else {
      d = 1.4 * t;
      p.trait([[10, 3.2 + d], [10, 11.6 + d]]);
      p.trait([[6.6, 8.2 + d], [10, 11.6 + d], [13.4, 8.2 + d]]);
    }
  }

  /* Un arc, et à son bout — aux deux si `double` — un chevron à angle droit qui suit la
     tangente, du contrôle vers le bout. */
  function flecheEnArc(p, double) {
    var de = [2.5, 12.5], c = [10, 0.5], vers = [17.5, 12.5], pts = [];
    for (var i = 0; i <= 16; i++) {
      var v = i / 16, u = 1 - v;
      pts.push([u * u * de[0] + 2 * u * v * c[0] + v * v * vers[0], u * u * de[1] + 2 * u * v * c[1] + v * v * vers[1]]);
    }
    p.trait(pts);
    var chevron = function (bout) {
      var dx = bout[0] - c[0], dy = bout[1] - c[1], l = Math.sqrt(dx * dx + dy * dy), ux = dx / l, uy = dy / l;
      var bras = 3.4, base = [bout[0] - ux * bras, bout[1] - uy * bras];
      p.trait([[base[0] - uy * bras, base[1] + ux * bras], bout, [base[0] + uy * bras, base[1] - ux * bras]]);
    };
    chevron(vers);
    if (double) chevron(de);
  }

  /* Le T des styles de texte : simple ; à liseré, un trait épais évidé de la couleur du
     fond ; ou évidé dans un fond plein aux coins arrondis. */
  function lettreT(p, creux, encadre) {
    var evide = function (pts, e) {
      p.parts.push('<polyline class="evide" points="' + pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') +
        '" stroke-width="' + e + '" fill="none"/>');
    };
    if (encadre) {
      p.plein([2.6, 3], [17.4, 17], 3);
      evide([[6.2, 6.8], [13.8, 6.8]], TRAIT);
      evide([[10, 6.8], [10, 13.6]], TRAIT);
      return;
    }
    var barre = [[5, 5], [15, 5]], jambage = [[10, 5], [10, 15.2]];
    if (!creux) { p.trait(barre); p.trait(jambage); return; }
    p.trait(barre, 4.2);
    p.trait(jambage, 4.2);
    evide(barre, 1.6);
    evide(jambage, 1.6);
  }

  /* Les chiffres 1 et 2, hauts de `h`, centrés en `c`. `evide` : le chiffre est découpé
     dans une pastille pleine, de la couleur du fond. */
  function un(p, c, h, alpha, evide) {
    var haut = c[1] - h / 2, bas = c[1] + h / 2;
    var pts = [[c[0] - 0.25 * h, haut + 0.28 * h], [c[0] + 0.12 * h, haut], [c[0] + 0.12 * h, bas]];
    if (evide) {
      p.parts.push('<polyline class="evide" points="' + pts.map(function (q) { return n(q[0]) + ',' + n(q[1]); }).join(' ') +
        '" stroke-width="' + TRAIT + '" fill="none"/>');
    } else {
      p.trait(pts, TRAIT, alpha);
    }
  }
  function deux(p, c, h, alpha) {
    var r = 0.3 * h;
    var pts = arc([c[0], c[1] - h / 2 + r], r, PI * 1.08, PI * 2.18, 16);
    pts.push([c[0] - 0.36 * h, c[1] + h / 2], [c[0] + 0.38 * h, c[1] + h / 2]);
    p.trait(pts, TRAIT, alpha);
  }

  function demiTour(p, t, ret) {
    var corps = [[4.4, 8], [11.6, 8]].concat(arc([11.6, 12], 4, -PI / 2, PI / 2, 20));
    corps.push([8, 16]);
    var pointe = [[7.6, 4.8], [4.4, 8], [7.6, 11.2]];
    if (ret) {
      corps = corps.map(function (q) { return [20 - q[0], q[1]]; });
      pointe = pointe.map(function (q) { return [20 - q[0], q[1]]; });
    }
    var ang = 0.26 * t * (ret ? 1 : -1);
    p.trait(tourner(corps, [10, 10.5], ang));
    p.trait(tourner(pointe, [10, 10.5], ang));
  }

  /** Le contenu SVG d'une icône à l'avancement `t`. */
  function dessiner(nom, t) {
    var f = dessins[nom];
    if (!f) throw new Error('icône inconnue : ' + nom);
    var p = new Pinceau();
    f(p, Math.max(0, Math.min(1, t || 0)));
    return p.parts.join('');
  }

  /** L'élément <svg> complet, au repos. */
  function svg(nom, classe) {
    return '<svg class="icone' + (classe ? ' ' + classe : '') + '" data-icone="' + nom +
      '" viewBox="0 0 20 20" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">' +
      dessiner(nom, 0) + '</svg>';
  }

  racine.IconesCC = { dessiner: dessiner, svg: svg, noms: Object.keys(dessins) };
})(typeof globalThis !== 'undefined' ? globalThis : this);
