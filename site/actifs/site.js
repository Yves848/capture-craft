/* Le site de Capture-Craft : ce que la page fait d'elle-même.
   Aucune dépendance. Tout ce qui est ici améliore une page
   déjà complète : sans script, le texte, les liens, les étapes et les écrans dessinés sont là, et
   les outils de l'éditeur se choisissent quand même. Le mouvement réduit est respecté partout. */
(function () {
  'use strict';

  var doc = document;
  var racine = doc.documentElement;
  racine.classList.add('js');

  var borne = function (x, a, b) { return x < a ? a : x > b ? b : x; };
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

  // Navigation compacte. Les liens ordinaires restent disponibles sans script.
  const menu = doc.querySelector('.menu-site');
  if (menu) {
    const entete = menu.closest('header');
    const ouvrir = ouvert => {
      menu.setAttribute('aria-expanded', String(ouvert));
      entete.classList.toggle('menu-ouvert', ouvert);
    };
    menu.addEventListener('click', () => ouvrir(!entete.classList.contains('menu-ouvert')));
    doc.addEventListener('click', e => { if (!menu.contains(e.target)) ouvrir(false); });
    entete.addEventListener('focusout', e => { if (!entete.contains(e.relatedTarget)) ouvrir(false); });
    doc.addEventListener('keydown', e => {
      if (e.key === 'Escape' && entete.classList.contains('menu-ouvert')) { ouvrir(false); menu.focus(); }
    });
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

  // ------------------------------------------------------------------ le film --
  // Il se joue quand il est à l'écran, sauf en mouvement réduit. Une pause du visiteur est gardée.
  var film = doc.querySelector('[data-film]');
  if (film && 'IntersectionObserver' in window && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    var parNous = false;
    var arrete = false;
    film.addEventListener('pause', function () { if (!parNous) arrete = true; parNous = false; });
    film.addEventListener('play', function () { arrete = false; });
    new IntersectionObserver(function (entrees) {
      var visible = entrees[entrees.length - 1].isIntersecting;
      if (visible && film.paused && !arrete) {
        var lance = film.play();
        if (lance) lance.catch(function () { /* refusé : les commandes restent */ });
      } else if (!visible && !film.paused) { parNous = true; film.pause(); }
    }, { threshold: 0.5 }).observe(film);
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
        // Au-dessus du coin haut gauche, comme dans l'application ; dans la zone si elle touche le haut.
        coteZone.setAttribute('transform', 'translate(' + Math.max(r.x - 10, 4).toFixed(1) + ' ' + (r.y > 60 ? r.y - 54 : r.y + 12).toFixed(1) + ')');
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
          var chiffre = element('text', { y: 10, fill: nomCouleur === 'jaune' ? app('noir') : app('blanc') });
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
          el.appendChild(element('rect', { fill: app('sous-mosaique') }));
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
