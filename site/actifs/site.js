/* Le site de Capture-Craft : ce que la page fait d'elle-même.
   Aucune dépendance hors icones.js (les icônes de l'app). Tout ce qui est ici améliore une page
   déjà complète : sans script, le texte, les liens, les étapes et les écrans dessinés sont là, et
   les outils de l'éditeur se choisissent quand même. Le mouvement réduit est respecté partout. */
(function () {
  'use strict';

  var doc = document;
  var racine = doc.documentElement;
  racine.classList.add('js');
  var mouvementReduit = matchMedia('(prefers-reduced-motion: reduce)');

  var borne = function (x, a, b) { return x < a ? a : x > b ? b : x; };
  var lerp = function (a, b, t) { return a + (b - a) * t; };
  var sortie = function (t) { t = borne(t, 0, 1); return 1 - Math.pow(1 - t, 3); };
  var tous = function (sel, dans) { return Array.prototype.slice.call((dans || doc).querySelectorAll(sel)); };

  function lire(cle) { try { return localStorage.getItem(cle); } catch (e) { return null; } }
  function garder(cle, valeur) { try { localStorage.setItem(cle, valeur); } catch (e) { /* navigation privée */ } }

  // ---------------------------------------------------------------- la racine --
  // `/` choisit la langue : celle déjà choisie ici, sinon celle du navigateur.
  if (racine.getAttribute('data-page') === 'racine') {
    var liens = tous('[data-racine-langues] a');
    var codes = liens.map(function (a) { return a.getAttribute('data-langue'); });
    var voulu = lire('cc-langue');
    if (codes.indexOf(voulu) < 0) {
      voulu = (navigator.languages || [navigator.language || ''])
        .map(function (l) { return String(l).slice(0, 2).toLowerCase(); })
        .filter(function (l) { return codes.indexOf(l) >= 0; })[0] || 'en';
    }
    var cible = liens[codes.indexOf(voulu)];
    if (cible) location.replace(cible.href);
    return;
  }

  tous('[data-langue]').forEach(function (a) {
    a.addEventListener('click', function () { garder('cc-langue', a.getAttribute('data-langue')); });
  });

  // ------------------------------------------------------------ la plateforme --
  // La touche principale est l'archive de la machine du visiteur ; un téléphone voit celle du Mac.
  var ua = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || '';
  var plateforme = /win/i.test(ua) ? 'win' : /linux/i.test(ua) && !/android/i.test(navigator.userAgent) ? 'linux' : 'mac';
  racine.setAttribute('data-plateforme', plateforme);
  tous('[data-telechargements]').forEach(function (groupe) {
    var la = groupe.querySelector('[data-archive="' + plateforme + '"]');
    if (!la) return;
    tous('[data-archive]', groupe).forEach(function (a) { a.classList.toggle('touche--principale', a === la); });
    if (la.parentNode === groupe) groupe.insertBefore(la, groupe.firstElementChild);
  });

  // --------------------------------------------------------------- les icônes --
  // Le geste de l'application : 180 ms à l'aller, 140 ms au retour, en sortie cubique.
  var Icones = window.IconesCC;
  function animer(svg, vers) {
    if (!Icones) return;
    var nom = svg.getAttribute('data-icone');
    var de = svg._t || 0;
    cancelAnimationFrame(svg._raf);
    if (mouvementReduit.matches || de === vers) { svg._t = vers; svg.innerHTML = Icones.dessiner(nom, vers); return; }
    var debut = performance.now();
    var duree = vers > de ? 180 : 140;
    var pas = function (maintenant) {
      var k = borne((maintenant - debut) / duree, 0, 1);
      svg._t = lerp(de, vers, sortie(k));
      svg.innerHTML = Icones.dessiner(nom, svg._t);
      if (k < 1) svg._raf = requestAnimationFrame(pas);
    };
    svg._raf = requestAnimationFrame(pas);
  }
  tous('.icone[data-icone]').forEach(function (svg) {
    if (svg.closest('[aria-hidden="true"], .ecran')) return; // les écrans dessinés restent tels quels
    var hote = svg.closest('button, a, label, tr, .avis') || svg;
    hote.addEventListener('pointerenter', function () { if (!hote.disabled) animer(svg, 1); });
    hote.addEventListener('pointerleave', function () { animer(svg, 0); });
    hote.addEventListener('focusin', function () { animer(svg, 1); });
    hote.addEventListener('focusout', function () { animer(svg, 0); });
  });

  // ------------------------------------------------- copier une commande --
  var corps = doc.body;
  if (navigator.clipboard) {
    tous('pre[data-copiable]').forEach(function (pre) {
      var bouton = doc.createElement('button');
      bouton.type = 'button';
      bouton.className = 'copier-code';
      bouton.textContent = corps.getAttribute('data-texte-copier');
      bouton.addEventListener('click', function () {
        navigator.clipboard.writeText(pre.querySelector('code').textContent.trim()).then(function () {
          bouton.textContent = corps.getAttribute('data-texte-copie');
          setTimeout(function () { bouton.textContent = corps.getAttribute('data-texte-copier'); }, 1600);
        }, function () { /* refusé : le texte reste sélectionnable */ });
      });
      // La touche vit dans une bande au-dessus du code, hors de la boîte qui défile.
      var bloc = doc.createElement('div');
      bloc.className = 'code-bloc' + (pre.classList.contains('decoupe') ? ' decoupe' : '');
      pre.classList.remove('decoupe');
      var bande = doc.createElement('div');
      bande.className = 'code-bande';
      bande.appendChild(bouton);
      pre.parentNode.insertBefore(bloc, pre);
      bloc.appendChild(bande);
      bloc.appendChild(pre);
    });
  }

  // ------------------------------------------------- le sommaire du guide --
  var sommaire = doc.querySelector('[data-sommaire]');
  if (sommaire && 'IntersectionObserver' in window) {
    var liensSommaire = tous('a', sommaire);
    var io = new IntersectionObserver(function (entrees) {
      entrees.forEach(function (e) {
        if (!e.isIntersecting) return;
        liensSommaire.forEach(function (a) {
          if (a.getAttribute('href') === '#' + e.target.id) a.setAttribute('aria-current', 'step');
          else a.removeAttribute('aria-current');
        });
      });
    }, { rootMargin: '-30% 0px -60% 0px' });
    var etapes = tous('.etape-guide');
    etapes.forEach(function (s) { io.observe(s); });
    // Au-dessus de la première étape (au chargement, ou d'un saut en haut), c'est elle qui est en cours.
    var enTete = function () {
      if (!etapes.length || etapes[0].getBoundingClientRect().top < window.innerHeight * 0.3) return;
      liensSommaire.forEach(function (a, i) {
        if (i === 0) a.setAttribute('aria-current', 'step'); else a.removeAttribute('aria-current');
      });
    };
    enTete();
    window.addEventListener('scroll', enTete, { passive: true });
  }

  // ---------------------------------------------------------------- la chaîne --
  // L'écran reste à côté des quatre temps ; celui qui passe au milieu de la fenêtre le règle.
  // Sans script, sous 60rem, l'écran montre la zone annotée, et les quatre temps se lisent à la suite.
  var chaine = doc.querySelector('[data-chaine]');
  if (chaine && 'IntersectionObserver' in window) {
    var ecran = chaine.querySelector('[data-chaine-ecran]');
    var temps = tous('.chaine__temps li', chaine);
    var large = matchMedia('(min-width: 60.0625rem)');
    var poser = function (li) {
      temps.forEach(function (x) { x.classList.toggle('est-courant', x === li); });
      ecran.setAttribute('data-temps', li ? li.getAttribute('data-temps') : '3');
    };
    var ioChaine = new IntersectionObserver(function (entrees) {
      if (!large.matches) return;
      entrees.forEach(function (e) { if (e.isIntersecting) poser(e.target); });
    }, { rootMargin: '-48% 0px -48% 0px' });
    temps.forEach(function (li) { ioChaine.observe(li); });
    var selonLargeur = function () { poser(large.matches ? temps[0] : null); };
    selonLargeur();
    if (large.addEventListener) large.addEventListener('change', selonLargeur);
  }

  // ------------------------------------------------------------- les outils --
  // Les touches de l'application choisissent l'outil montré, quand le clavier y est.
  var choixOutils = doc.querySelector('[data-outils]');
  if (choixOutils) {
    choixOutils.addEventListener('keydown', function (ev) {
      if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
      var nom = { p: 'projecteur', g: 'loupe', d: 'bulle', n: 'numero', m: 'masque' }[String(ev.key).toLowerCase()];
      var radio = nom && doc.getElementById('o-' + nom);
      if (!radio) return;
      radio.checked = true;
      radio.focus();
      ev.preventDefault();
    });
  }

  // -------------------------------------------------------- le champ de signes --
  // Le champ du thème : des caractères sur la cellule de --cell-w × --cell-h, absents autour du
  // texte, denses vers l'éditeur. Sous le pointeur, une loupe grossit deux fois les cellules,
  // comme la loupe de la sélection dans l'application. 30 images par seconde, à l'arrêt hors de l'écran ; une seule image fixe, sans
  // loupe, sous le mouvement réduit.
  var RAMPE = ' .:-=+*#%@';
  function bruit(x, y) {
    var h = function (i, j) { var s = Math.sin(i * 127.1 + j * 311.7) * 43758.5453; return s - Math.floor(s); };
    var ix = Math.floor(x), iy = Math.floor(y), fx = x - ix, fy = y - iy;
    var ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy);
    return lerp(lerp(h(ix, iy), h(ix + 1, iy), ux), lerp(h(ix, iy + 1), h(ix + 1, iy + 1), ux), uy);
  }
  function champ(canvas) {
    var ctx = canvas.getContext('2d');
    var hote = canvas.parentElement;
    if (!ctx || !hote) return;
    var styles = getComputedStyle(racine);
    var jeton = function (n) { return styles.getPropertyValue(n).trim(); };
    var teintes = [], bord = '';
    // Les teintes suivent le mode : mode.js annonce chaque bascule par l'événement cc-mode.
    function lireLesTeintes() {
      teintes = ['--color-glyph-1', '--color-glyph-2', '--color-glyph-3', '--color-glyph-4', '--color-accent-deep'].map(jeton);
      bord = jeton('--color-accent');
    }
    lireLesTeintes();
    var police = jeton('--font-outlier');
    var CW = parseFloat(jeton('--cell-w')) || 8, CH = parseFloat(jeton('--cell-h')) || 16, LOUPE = 84;
    var l = 0, h = 0, dpr = 1, visible = false, pointeur = null, dernier = 0, raf = 0, t0 = performance.now();
    var calme = [], cols = 0, rangs = 0;

    // Aucun signe sous le texte : chaque cellule garde sa distance aux blocs marqués
    // data-champ-calme, et le champ ne s'épaissit qu'à 72 px de leurs bords.
    function mesurerLeCalme() {
      var o = hote.getBoundingClientRect();
      var blocs = tous('[data-champ-calme]', hote).map(function (b) {
        var r = b.getBoundingClientRect();
        return { g: r.left - o.left, d: r.right - o.left, h: r.top - o.top, b: r.bottom - o.top };
      });
      cols = Math.ceil(l / CW); rangs = Math.ceil(h / CH);
      calme = new Float32Array(cols * rangs);
      for (var r = 0; r < rangs; r++) {
        for (var c = 0; c < cols; c++) {
          var x = c * CW + CW / 2, y = r * CH + CH / 2, f = 1;
          blocs.forEach(function (b) {
            var dx = Math.max(b.g - x, 0, x - b.d), dy = Math.max(b.h - y, 0, y - b.b);
            f = Math.min(f, borne((Math.hypot(dx, dy) - 12) / 72, 0, 1));
          });
          calme[r * cols + c] = f;
        }
      }
    }
    function niveau(x, y, t, c, r) {
      var rampe = l < 900 ? 0.8 : borne((x / l - 0.25) * 2, 0, 1);
      var densite = rampe * (calme[r * cols + c] || 0);
      if (densite <= 0) return 0;
      var n = bruit(x / 46 + t * 0.12, y / 30) * 0.65 + bruit(x / 13 - t * 0.05, y / 9 + t * 0.04) * 0.35;
      return borne((n - 0.32) * 1.9 * densite, 0, 1);
    }
    function dessiner(maintenant) {
      var t = mouvementReduit.matches ? 0 : (maintenant - t0) / 1000;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, l, h);
      ctx.font = '400 12px ' + police;
      ctx.textBaseline = 'middle';
      ctx.textAlign = 'center';
      var lots = teintes.map(function () { return []; });
      var p = mouvementReduit.matches ? null : pointeur;
      for (var r = 0; r < rangs; r++) {
        for (var c = 0; c < cols; c++) {
          var x = c * CW + CW / 2, y = r * CH + CH / 2, sx = x, sy = y, renfort = 0;
          if (p) {
            var dx = x - p.x, dy = y - p.y;
            if (dx * dx + dy * dy < LOUPE * LOUPE) { sx = p.x + dx / 2; sy = p.y + dy / 2; renfort = 0.22; }
          }
          var k = niveau(sx, sy, t, borne(Math.floor(sx / CW), 0, cols - 1), borne(Math.floor(sy / CH), 0, rangs - 1));
          if (renfort && k > 0) k = borne(k + renfort, 0, 1);
          var i = Math.floor(k * (RAMPE.length - 1));
          if (i <= 0) continue;
          var teinte = Math.min(teintes.length - 1, Math.floor(k * teintes.length));
          lots[teinte].push(x, y, i);
        }
      }
      lots.forEach(function (lot, n) {
        ctx.fillStyle = teintes[n];
        for (var j = 0; j < lot.length; j += 3) ctx.fillText(RAMPE[lot[j + 2]], lot[j], lot[j + 1]);
      });
      if (p) {
        ctx.strokeStyle = bord;
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.arc(p.x, p.y, LOUPE, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
    function boucle(maintenant) {
      raf = 0;
      if (!visible || doc.hidden || mouvementReduit.matches) return;
      if (maintenant - dernier >= 1000 / 30) { dernier = maintenant; dessiner(maintenant); }
      raf = requestAnimationFrame(boucle);
    }
    function relancer() {
      if (mouvementReduit.matches || !visible) { dessiner(performance.now()); return; }
      if (!raf) raf = requestAnimationFrame(boucle);
    }
    function mesurer() {
      var r = hote.getBoundingClientRect();
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      l = Math.max(1, Math.round(r.width));
      h = Math.max(1, Math.round(r.height));
      canvas.width = Math.round(l * dpr);
      canvas.height = Math.round(h * dpr);
      mesurerLeCalme();
      dessiner(performance.now());
    }
    racine.classList.add('a-champ');
    mesurer();
    // La première image, et la seule sous le mouvement réduit, attend la police mono.
    if (doc.fonts && doc.fonts.load) doc.fonts.load('400 12px ' + police).then(function () { dessiner(performance.now()); }, function () {});
    if ('ResizeObserver' in window) new ResizeObserver(mesurer).observe(hote);
    if ('IntersectionObserver' in window) {
      new IntersectionObserver(function (e) { visible = e[0].isIntersecting; relancer(); }).observe(hote);
    } else { visible = true; relancer(); }
    hote.addEventListener('pointermove', function (ev) {
      if (ev.pointerType !== 'mouse') return;
      var r = hote.getBoundingClientRect();
      pointeur = { x: ev.clientX - r.left, y: ev.clientY - r.top };
    });
    hote.addEventListener('pointerleave', function () { pointeur = null; if (mouvementReduit.matches) dessiner(0); });
    doc.addEventListener('visibilitychange', relancer);
    doc.addEventListener('cc-mode', function () { lireLesTeintes(); dessiner(performance.now()); });
    if (mouvementReduit.addEventListener) mouvementReduit.addEventListener('change', relancer);
  }
  tous('[data-champ]').forEach(champ);

  // ======================================================================
  // L'essai : l'écran figé, la zone, six outils. Rien ne quitte la page.
  // ======================================================================
  var essai = doc.querySelector('[data-essai]');
  if (essai) essaiALaMain(essai);

  function essaiALaMain(racineEssai) {
    var q = function (sel) { return racineEssai.querySelector(sel); };
    var NS = 'http://www.w3.org/2000/svg';
    var toile = q('[data-essai-toile]');
    var svg = q('[data-essai-svg]');
    var defs = q('[data-essai-defs]');
    var clip = q('[data-essai-clip]');
    var voile = q('[data-essai-voile]');
    var ombre = q('[data-essai-ombre]');
    var cadreZone = q('[data-essai-cadre]');
    var coteZone = q('[data-essai-cote]');
    var coteTexte = q('[data-essai-cote-texte]');
    var groupeMasques = q('[data-essai-masques]');
    var groupeProjecteurs = q('[data-essai-projecteurs]');
    var groupeAnnotations = q('[data-essai-annotations]');
    var aide = q('[data-essai-aide]');
    var etat = q('[data-essai-etat]');
    var dimensions = q('[data-essai-dimensions]');
    var boutonsOutils = tous('[data-essai-outil]', racineEssai);
    var boutonsCouleurs = tous('[data-essai-couleur]', racineEssai);
    var annuler = q('[data-essai-annuler]');
    var recommencer = q('[data-essai-recommencer]');
    var msg = function (cle) { return racineEssai.getAttribute('data-msg-' + cle) || ''; };

    var stylesApp = getComputedStyle(racine);
    var app = function (nom) { return stylesApp.getPropertyValue('--app-' + nom).trim(); };
    var zone = null, outil = 'zone', nomCouleur = 'rouge', couleur = app('rouge'), geste = null, numero = 0;
    var annotations = [];

    function point(ev) {
      var m = svg.getScreenCTM();
      if (!m) return [0, 0];
      var p = new DOMPoint(ev.clientX, ev.clientY).matrixTransform(m.inverse());
      return [borne(p.x, 0, 1600), borne(p.y, 0, 1000)];
    }
    function rect(a, b) {
      return { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), w: Math.abs(b[0] - a[0]), h: Math.abs(b[1] - a[1]) };
    }
    function poser(el, r) {
      el.setAttribute('x', r.x.toFixed(1)); el.setAttribute('y', r.y.toFixed(1));
      el.setAttribute('width', r.w.toFixed(1)); el.setAttribute('height', r.h.toFixed(1));
    }
    function element(nom, attrs) {
      var el = doc.createElementNS(NS, nom);
      for (var k in attrs) el.setAttribute(k, attrs[k]);
      return el;
    }
    function dire(texte) { etat.textContent = texte; }
    function chemin(r) { return 'M' + r.x + ' ' + r.y + 'h' + r.w + 'v' + r.h + 'h' + (-r.w) + 'Z'; }

    function dessinerZone(r) {
      voile.setAttribute('d', 'M0 0H1600V1000H0Z' + (r ? chemin(r) : ''));
      var vide = { x: 0, y: 0, w: 0, h: 0 };
      poser(ombre, r || vide); poser(cadreZone, r || vide); poser(clip, r || vide);
      coteZone.style.setProperty('display', r && r.w > 40 ? 'inline' : 'none');
      if (r) {
        coteZone.setAttribute('transform', 'translate(' + Math.max(r.x, r.x + r.w - 166).toFixed(1) + ' ' + Math.min(r.y + r.h + 12, 954).toFixed(1) + ')');
        coteTexte.textContent = Math.round(r.w * 2) + ' × ' + Math.round(r.h * 2);
        dimensions.textContent = Math.round(r.w * 2) + ' × ' + Math.round(r.h * 2) + ' px';
      } else {
        dimensions.textContent = '';
      }
    }

    function choisirOutil(nom) {
      if (nom !== 'zone' && !zone) return;
      outil = nom;
      boutonsOutils.forEach(function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-essai-outil') === nom)); });
      if (nom !== 'zone') {
        var b = q('[data-essai-outil="' + nom + '"]');
        var libelle = b && b.querySelector('span');
        dire(msg('outil').replace('{outil}', libelle ? libelle.textContent : nom));
      }
    }
    function activerOutils(oui) {
      boutonsOutils.forEach(function (b) { if (b.getAttribute('data-essai-outil') !== 'zone') b.disabled = !oui; });
    }
    function compter() {
      annuler.disabled = annotations.length === 0;
      if (annotations.length) dire(annotations.length === 1 ? msg('une') : msg('plusieurs').replace('{n}', annotations.length));
    }
    function retirer(a) { a.el.remove(); if (a.filtre) a.filtre.remove(); }

    function toutEffacer(message) {
      zone = null; geste = null;
      annotations.forEach(retirer);
      annotations = [];
      dessinerZone(null);
      activerOutils(false);
      choisirOutil('zone');
      aide.classList.remove('est-cachee');
      annuler.disabled = true;
      dire(message || msg('depart'));
    }

    function fixerZone(r) {
      zone = r;
      dessinerZone(r);
      activerOutils(true);
      choisirOutil('rectangle');
      dire(msg('trace').replace('{l}', Math.round(r.w * 2)).replace('{h}', Math.round(r.h * 2)));
    }

    // Une annotation, dessinée de a à b avec l'outil courant.
    function forme(nom, a, b, el, filtre) {
      if (nom === 'rectangle') {
        el = el || element('rect', { fill: 'none', 'stroke-width': 7, rx: 6, stroke: couleur });
        poser(el, rect(a, b));
      } else if (nom === 'surligneur') {
        el = el || element('line', { 'stroke-width': 34, 'stroke-opacity': 0.45, stroke: nomCouleur === 'rouge' ? app('jaune') : couleur });
        el.setAttribute('x1', a[0]); el.setAttribute('y1', a[1]); el.setAttribute('x2', b[0]); el.setAttribute('y2', b[1]);
      } else if (nom === 'fleche') {
        el = el || element('path', { fill: 'none', 'stroke-width': 7, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', stroke: couleur });
        var dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1;
        var ux = -dx / l, uy = -dy / l, L = Math.min(32, l * 0.45), c = Math.cos(0.61), s = Math.sin(0.61);
        var b1 = [b[0] + L * (ux * c - uy * s), b[1] + L * (ux * s + uy * c)];
        var b2 = [b[0] + L * (ux * c + uy * s), b[1] + L * (-ux * s + uy * c)];
        el.setAttribute('d', 'M' + a.join(' ') + 'L' + b.join(' ') + 'M' + b1.join(' ') + 'L' + b.join(' ') + 'L' + b2.join(' '));
      } else if (nom === 'numero') {
        // Un clic pose l'étape suivante ; le geste la déplace.
        if (!el) {
          var n = annotations.filter(function (x) { return x.type === 'numero'; }).length + 1;
          el = element('g', { 'font-weight': 700, 'font-size': 28, 'text-anchor': 'middle' });
          el.appendChild(element('circle', { r: 26, fill: couleur, stroke: app('blanc'), 'stroke-width': 4 }));
          var chiffre = element('text', { y: 10, fill: nomCouleur === 'jaune' ? app('encre') : app('blanc') });
          chiffre.textContent = String(n);
          el.appendChild(chiffre);
        }
        el.setAttribute('transform', 'translate(' + b[0].toFixed(1) + ' ' + b[1].toFixed(1) + ')');
      } else if (nom === 'projecteur') {
        // Tout s'assombrit dans la zone, sauf le rectangle tracé.
        el = el || element('path', { fill: app('projecteur'), 'fill-rule': 'evenodd' });
        el.setAttribute('d', chemin(zone) + chemin(rect(a, b)));
      } else if (nom === 'masque') {
        var r = rect(a, b);
        if (!el) {
          var id = 'essai-mosaique-' + (++numero);
          filtre = element('filter', { id: id, filterUnits: 'userSpaceOnUse', primitiveUnits: 'userSpaceOnUse' });
          filtre.appendChild(element('feGaussianBlur', { in: 'SourceGraphic', stdDeviation: 7, result: 'flou' }));
          filtre.appendChild(element('feFlood', { width: 2, height: 2, 'flood-color': stylesApp.getPropertyValue('--masque-plein').trim() }));
          filtre.appendChild(element('feComposite', { width: 20, height: 20 }));
          filtre.appendChild(element('feTile', { result: 'grille' }));
          filtre.appendChild(element('feComposite', { in: 'flou', in2: 'grille', operator: 'in' }));
          filtre.appendChild(element('feMorphology', { operator: 'dilate', radius: 9 }));
          defs.appendChild(filtre);
          el = element('g', {});
          el.appendChild(element('rect', { fill: app('toile') }));
          var image = element('g', { filter: 'url(#' + id + ')' });
          image.appendChild(element('use', { href: '#scene-ticket' }));
          el.appendChild(image);
        }
        var x = Math.floor(r.x / 20) * 20, y = Math.floor(r.y / 20) * 20;
        var w = Math.ceil((r.x + r.w - x) / 20) * 20, h = Math.ceil((r.y + r.h - y) / 20) * 20;
        poser(el.firstChild, { x: x, y: y, w: w, h: h });
        [['x', x], ['y', y], ['width', w], ['height', h]].forEach(function (kv) { filtre.setAttribute(kv[0], kv[1]); });
        var fl = filtre.children[1], co = filtre.children[2];
        fl.setAttribute('x', x + 9); fl.setAttribute('y', y + 9);
        co.setAttribute('x', x); co.setAttribute('y', y);
      }
      return { el: el, filtre: filtre };
    }
    function groupe(nom) {
      return nom === 'masque' ? groupeMasques : nom === 'projecteur' ? groupeProjecteurs : groupeAnnotations;
    }

    toile.addEventListener('pointerdown', function (ev) {
      if (ev.button !== 0) return;
      var a = point(ev);
      if (outil === 'zone' || !zone) {
        if (zone) toutEffacer();
        geste = { type: 'zone', a: a };
      } else {
        var dans = a[0] >= zone.x && a[0] <= zone.x + zone.w && a[1] >= zone.y && a[1] <= zone.y + zone.h;
        if (!dans) return;
        var f = forme(outil, a, a);
        groupe(outil).appendChild(f.el);
        geste = { type: outil, a: a, el: f.el, filtre: f.filtre };
      }
      aide.classList.add('est-cachee');
      toile.setPointerCapture(ev.pointerId);
      // preventDefault empêche aussi le focus : sans lui, les lettres des outils et Ctrl+Z
      // ne répondraient qu'après un passage au clavier.
      if (doc.activeElement !== toile) toile.focus({ preventScroll: true });
      ev.preventDefault();
    });
    toile.addEventListener('pointermove', function (ev) {
      if (!geste) return;
      var b = point(ev);
      if (geste.type === 'zone') dessinerZone(rect(geste.a, b));
      else forme(geste.type, geste.a, b, geste.el, geste.filtre);
      geste.b = b;
    });
    function finir() {
      if (!geste) return;
      var g = geste; geste = null;
      var b = g.b || g.a;
      var r = rect(g.a, b);
      if (g.type === 'zone') {
        if (r.w < 16 || r.h < 16) { toutEffacer(); return; }
        fixerZone(r);
        return;
      }
      if (g.type !== 'numero' && Math.hypot(b[0] - g.a[0], b[1] - g.a[1]) < 10) { retirer(g); return; }
      annotations.push({ el: g.el, filtre: g.filtre, type: g.type });
      compter();
    }
    toile.addEventListener('pointerup', finir);
    toile.addEventListener('pointercancel', function () {
      if (geste && geste.el) retirer(geste);
      geste = null;
    });

    boutonsOutils.forEach(function (b) {
      b.addEventListener('click', function () { choisirOutil(b.getAttribute('data-essai-outil')); });
    });
    boutonsCouleurs.forEach(function (b) {
      b.addEventListener('click', function () {
        nomCouleur = b.getAttribute('data-essai-couleur');
        couleur = app(nomCouleur);
        boutonsCouleurs.forEach(function (o) { o.setAttribute('aria-pressed', String(o === b)); });
      });
    });
    annuler.addEventListener('click', function () {
      var a = annotations.pop();
      if (a) retirer(a);
      if (annotations.length) compter();
      else { annuler.disabled = true; if (zone) dire(msg('trace').replace('{l}', Math.round(zone.w * 2)).replace('{h}', Math.round(zone.h * 2))); }
    });
    recommencer.addEventListener('click', function () { toutEffacer(); });

    // Le clavier, seulement quand l'essai a le focus : la page ne vole aucune touche.
    racineEssai.addEventListener('keydown', function (ev) {
      if (ev.altKey) return;
      var cle = ev.key;
      if ((ev.metaKey || ev.ctrlKey) && (cle === 'z' || cle === 'Z')) {
        if (!annuler.disabled) { annuler.click(); ev.preventDefault(); }
        return;
      }
      if (ev.metaKey || ev.ctrlKey) return;
      if (cle === 'Escape') {
        if (geste) { if (geste.el) retirer(geste); geste = null; dessinerZone(zone); }
        else if (zone) toutEffacer(msg('annule'));
        ev.preventDefault();
        return;
      }
      if ((cle === 'Enter' || cle === ' ') && ev.target === toile && !zone) {
        fixerZone({ x: 420, y: 240, w: 760, h: 520 });
        aide.classList.add('est-cachee');
        ev.preventDefault();
        return;
      }
      var parLettre = { f: 'fleche', r: 'rectangle', s: 'surligneur', n: 'numero', p: 'projecteur', m: 'masque' }[String(cle).toLowerCase()];
      if (parLettre && zone) { choisirOutil(parLettre); ev.preventDefault(); }
    });

    toutEffacer();
  }
})();
