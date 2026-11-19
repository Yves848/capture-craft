/* Le site de Capture-Craft : ce que la page fait d'elle-même.
   Aucune dépendance hors scrollcraft (le défilement) et icones.js (les icônes de l'app).
   Tout ce qui est ici améliore une page déjà complète : sans script, le texte, les liens,
   les étapes et l'écran annoté sont là. Le mouvement réduit est respecté partout. */
(function () {
  'use strict';

  var doc = document;
  var racine = doc.documentElement;
  var reduit = matchMedia('(prefers-reduced-motion: reduce)').matches;
  var langue = racine.lang || 'fr';

  var borne = function (x, a, b) { return x < a ? a : x > b ? b : x; };
  var lerp = function (a, b, t) { return a + (b - a) * t; };
  var sortie = function (t) { t = borne(t, 0, 1); return 1 - Math.pow(1 - t, 3); };
  var segment = function (p, de, a) { return borne((p - de) / (a - de), 0, 1); };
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
  // Les touches montrées sont celles de la machine du visiteur ; un téléphone voit celles du Mac.
  var ua = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || '';
  racine.setAttribute('data-plateforme', /win/i.test(ua) ? 'win' : 'mac');

  // --------------------------------------------------------------- les icônes --
  // Le geste de l'application : 180 ms à l'aller, 140 ms au retour, en sortie cubique.
  var Icones = window.IconesCC;
  function animer(svg, vers) {
    if (!Icones) return;
    var nom = svg.getAttribute('data-icone');
    var de = svg._t || 0;
    cancelAnimationFrame(svg._raf);
    if (reduit || de === vers) { svg._t = vers; svg.innerHTML = Icones.dessiner(nom, vers); return; }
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
    if (svg.closest('[data-outil]')) return; // la chaîne les anime elle-même
    var hote = svg.closest('button, a, tr, .icone-boite, .avis') || svg;
    hote.addEventListener('pointerenter', function () { if (!hote.disabled) animer(svg, 1); });
    hote.addEventListener('pointerleave', function () { animer(svg, 0); });
    hote.addEventListener('focusin', function () { animer(svg, 1); });
    hote.addEventListener('focusout', function () { animer(svg, 0); });
  });

  // ---------------------------------------------- la cote de la couverture --
  var cadre = doc.querySelector('[data-cadre]');
  var cote = doc.querySelector('[data-cote]');
  if (cadre && cote && 'ResizeObserver' in window) {
    new ResizeObserver(function () {
      var r = cadre.getBoundingClientRect();
      var d = window.devicePixelRatio || 1;
      cote.textContent = Math.round(r.width * d) + ' × ' + Math.round(r.height * d);
    }).observe(cadre);
  }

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
      pre.appendChild(bouton);
      pre.classList.add('a-copier');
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
    tous('.etape-guide').forEach(function (s) { io.observe(s); });
  }

  // ------------------------------------------------------------ le silence --
  // Les touches s'enfoncent une fois quand elles passent au milieu de l'écran.
  var silence = doc.querySelector('[data-silence]');
  if (silence && !reduit && 'IntersectionObserver' in window) {
    new IntersectionObserver(function (entrees) {
      entrees.forEach(function (e) {
        if (!e.isIntersecting) return;
        silence.classList.add('est-appuye');
        setTimeout(function () { silence.classList.remove('est-appuye'); }, 260);
      });
    }, { rootMargin: '-48% 0px -48% 0px' }).observe(silence);
  }

  // ------------------------------------------------------ le défilement --
  var chaine = doc.querySelector('[data-chaine]');
  var joue = !!(chaine && window.ScrollCraft && !reduit);
  if (chaine && !joue) chaine.removeAttribute('data-sc-act');
  // Sans mouvement, le rail des fichiers ne défile pas en travers : il se pose en grille,
  // les quatre captures visibles d'emblée, sans hauteur épinglée où rien ne bouge.
  var fichiers = doc.querySelector('.fichiers[data-sc-act]');
  if (fichiers && reduit) fichiers.removeAttribute('data-sc-act');
  if (window.ScrollCraft && doc.querySelector('[data-sc-act]')) {
    window.ScrollCraft.mount(doc);
    racine.classList.add('avec-defilement');
  }

  // L'horloge de la scène marche à l'heure du visiteur, s'arrête pendant le gel, puis repart.
  // Les secondes rendent l'arrêt visible.
  var horloge = doc.querySelector('[data-horloge]');
  var formatHorloge = new Intl.DateTimeFormat(langue, { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', second: '2-digit' });
  // gel : l'instant de la capture, qui nomme le fichier. horlogeArretee : l'écran est figé en ce moment.
  var gel = null, horlogeArretee = false;
  function maintenant() { return gel || new Date(); }
  if (horloge) {
    var montrer = function () { if (!horlogeArretee) horloge.textContent = formatHorloge.format(new Date()); };
    montrer();
    setInterval(montrer, 1000);
  }

  if (chaine) jouerLaChaine(chaine, joue);
  var essai = doc.querySelector('[data-essai]');
  if (essai) essaiALaMain(essai);

  // ======================================================================
  // La chaîne : l'écran se fige, la zone se trace, la vignette tombe, l'éditeur
  // annote, la capture file dans la bibliothèque. Tout est une fonction de p :
  // remonter la page rejoue la chaîne à l'envers, à l'image près.
  // ======================================================================
  function jouerLaChaine(chaine, joue) {
    var q = function (sel) { return chaine.querySelector(sel); };
    var ecran = q('[data-ecran]');
    var etapes = tous('[data-etapes] > li', chaine);
    var compteur = tous('.chaine__compteur i', chaine);
    var ancres = tous('[data-ancre]', chaine);
    var index = doc.querySelector('[data-index]');
    var liensIndex = index ? tous('a', index) : [];
    var essaiSection = doc.querySelector('[data-essai-section]');

    var voile = q('[data-voile]');
    var selOmbre = q('[data-sel-ombre]');
    var selCadre = q('[data-sel-cadre]');
    var selCote = q('[data-sel-cote]');
    var selCoteTexte = q('[data-sel-cote-texte]');
    var retH = q('[data-ret-h]');
    var retV = q('[data-ret-v]');
    var loupePos = q('[data-loupe-pos]');
    var loupeImage = q('[data-loupe-image]');
    var pointeur = q('[data-pointeur]');
    var vignette = q('[data-mini-vignette]');
    var crayonVignette = vignette && vignette.querySelector('[data-icone="crayon"]');
    var editeur = q('[data-editeur]');
    var biblio = q('[data-bibliotheque]');
    var copier = q('[data-copier]');
    var outilNom = q('[data-outil-nom]');
    var outilTouche = q('[data-outil-touche]');
    var etatAnnotations = q('[data-etat-annotations]');
    var etatNom = q('[data-etat-nom]');
    var provenance = q('[data-provenance]');
    var outils = {};
    tous('[data-outil]', chaine).forEach(function (s) { outils[s.getAttribute('data-outil')] = s; });
    var a = {
      surligneur: q('[data-a="surligneur"]'),
      rectangle: q('[data-a="rectangle"]'),
      fleche: q('[data-a="fleche"]'),
      flecheCorps: q('[data-fleche-corps]'),
      flecheTete: q('[data-fleche-tete]'),
      masque: q('[data-masque-clip]'),
      texte: q('[data-a="texte"]')
    };
    var texteComplet = a.texte ? a.texte.textContent : '';
    var formatNom = editeur ? editeur.getAttribute('data-format-nom') : '';
    var essaiTextes = doc.querySelector('[data-essai]');
    var lettres = { selection: 'V', fleche: 'F', ligne: 'L', rectangle: 'R', ellipse: 'E', crayon: 'C', surligneur: 'S', texte: 'T', masque: 'M' };

    // La zone de la démonstration, dans les coordonnées de la scène (1600 × 1000, un écran
    // 2× : un point de scène vaut deux pixels).
    var Z0 = [360, 225], Z1 = [1110, 790];
    var bornes = [0, 0.2, 0.38, 0.56, 0.8, 1.0001];

    function etapeDe(p) { for (var i = 0; i < 5; i++) if (p < bornes[i + 1]) return i + 1; return 5; }

    // Les ancres #etape-N tombent là où la scène montre l'étape ; le rail y mène.
    function placerAncres() {
      var course = chaine.offsetHeight - innerHeight;
      ancres.forEach(function (an, i) {
        var top = joue ? parseFloat(an.getAttribute('data-ancre')) * course : (etapes[i] ? etapes[i].offsetTop : 0);
        an.style.setProperty('top', Math.max(0, Math.round(top)) + 'px');
      });
    }

    function nomDeFichier(d) {
      var z = function (n) { return String(n).padStart(2, '0'); };
      return formatNom
        .replace('{date}', d.getFullYear() + '-' + z(d.getMonth() + 1) + '-' + z(d.getDate()))
        .replace('{heure}', z(d.getHours()) + '.' + z(d.getMinutes()) + '.' + z(d.getSeconds()));
    }
    // La capture que la chaîne vient de faire est aussi la première du rail et de l'arborescence :
    // même nom, même date, celle du gel.
    var provNoms = tous('[data-provenance-nom]'), provDate = doc.querySelector('[data-provenance-date]');
    var provMois = doc.querySelector('[data-provenance-mois]');
    function majProvenance() {
      var d = maintenant();
      var nom = nomDeFichier(d);
      if (etatNom) etatNom.textContent = nom;
      provNoms.forEach(function (el) { el.textContent = nom; });
      if (provDate) provDate.textContent = new Intl.DateTimeFormat(langue, { day: 'numeric', month: 'long', year: 'numeric' }).format(d) + ', ' +
        new Intl.DateTimeFormat(langue, { hour: '2-digit', minute: '2-digit' }).format(d);
      if (provMois) provMois.textContent = d.getFullYear() + '-' + String(d.getMonth() + 1).padStart(2, '0') + '/';
      if (provenance) {
        var jour = new Intl.RelativeTimeFormat(langue, { numeric: 'auto' }).format(0, 'day');
        provenance.textContent = jour.charAt(0).toUpperCase() + jour.slice(1) + ', ' +
          new Intl.DateTimeFormat(langue, { hour: '2-digit', minute: '2-digit' }).format(d);
      }
    }

    if (!joue) {
      majProvenance();
      placerAncres();
      addEventListener('resize', placerAncres);
      return;
    }
    chaine.classList.add('est-animee');

    // Un point d'un élément HTML de l'écran, dans les coordonnées de la scène.
    function pointDe(el) {
      var e = ecran.getBoundingClientRect(), r = el.getBoundingClientRect();
      return [((r.left + r.width / 2) - e.left) / e.width * 1600, ((r.top + r.height / 2) - e.top) / e.height * 1000];
    }
    var cibles = null;
    function mesurer() {
      // Les fenêtres sont mesurées visibles, sinon leur transformation fausse la mesure.
      [vignette, editeur].forEach(function (el) { el.classList.add('est-mesure'); });
      cibles = { crayon: pointDe(crayonVignette), copier: pointDe(copier) };
      [vignette, editeur].forEach(function (el) { el.classList.remove('est-mesure'); });
      placerAncres();
      dernier = -1;
      planifier();
    }

    function poserRect(el, x, y, w, h) {
      el.setAttribute('x', x.toFixed(1)); el.setAttribute('y', y.toFixed(1));
      el.setAttribute('width', Math.max(0, w).toFixed(1)); el.setAttribute('height', Math.max(0, h).toFixed(1));
    }
    function basculer(el, classe, oui) { if (el && el.classList.contains(classe) !== oui) el.classList.toggle(classe, oui); }

    var outilActif = null;
    function activerOutil(nom) {
      if (outilActif === nom) return;
      if (outilActif && outils[outilActif]) {
        outils[outilActif].classList.remove('est-actif');
        var ancien = outils[outilActif].querySelector('.icone');
        if (ancien) animer(ancien, 0);
      }
      outilActif = nom;
      var s = outils[nom];
      if (!s) return;
      s.classList.add('est-actif');
      var ic = s.querySelector('.icone');
      if (ic) animer(ic, 1);
      if (outilNom) outilNom.textContent = s.getAttribute('data-nom');
      if (outilTouche) outilTouche.textContent = lettres[nom];
    }

    var dernier = -1;
    function rendre(p) {
      // 1. Le raccourci : le pointeur va au bouton, puis tout se fige, net.
      var gele = p >= 0.1 && p < 0.37;
      // L'instant de la capture est pris dès le raccourci passé, même si le défilement saute
      // le gel (lien de la marge, défilement rapide) : le fichier rangé porte toujours une heure vraie.
      if (p >= 0.1 && !gel) { gel = new Date(); majProvenance(); }
      if (p < 0.1 && gel) gel = null;
      if (gele !== horlogeArretee) {
        horlogeArretee = gele;
        if (horloge && !gele) horloge.textContent = formatHorloge.format(new Date());
      }
      basculer(ecran, 'est-gele', gele);

      // Le pointeur.
      var pt = null, presse = false;
      if (p < 0.1) {
        var k = sortie(segment(p, 0, 0.08));
        pt = [lerp(1180, 520, k), lerp(860, 742, k)];
        presse = p > 0.08;
      } else if (p >= 0.37 && p < 0.56 && cibles) {
        var k2 = sortie(segment(p, 0.4, 0.5));
        pt = [lerp(Z1[0], cibles.crayon[0], k2), lerp(Z1[1], cibles.crayon[1], k2)];
        presse = p > 0.5;
      } else if (p >= 0.78 && p < 0.86 && cibles) {
        var k3 = sortie(segment(p, 0.78, 0.82));
        pt = [lerp(1000, cibles.copier[0], k3), lerp(500, cibles.copier[1], k3)];
        presse = p > 0.82;
      }
      pointeur.style.setProperty('visibility', pt ? 'visible' : 'hidden');
      if (pt) pointeur.setAttribute('transform', 'translate(' + pt[0].toFixed(1) + ' ' + pt[1].toFixed(1) + ')' + (presse ? ' scale(0.88)' : ''));

      // 2. La zone : tracée du coin haut-gauche au coin bas-droit, cote et loupe au coin.
      var trace = sortie(segment(p, 0.14, 0.34));
      var traceEnCours = gele && p >= 0.12;
      basculer(ecran, 'est-trace', traceEnCours);
      // La loupe suit le glissé, comme dans l'application : au repos sur un coin, elle ne
      // montrerait qu'un disque blanc, les deux coins de la zone tombant sur du fond.
      basculer(ecran, 'est-loupe', traceEnCours && trace > 0.02 && trace < 0.97);
      var cx = lerp(Z0[0], Z1[0], trace), cy = lerp(Z0[1], Z1[1], trace);
      var w = cx - Z0[0], h = cy - Z0[1];
      voile.setAttribute('d', 'M0 0H1600V1000H0Z' + (w > 0 ? 'M' + Z0[0] + ' ' + Z0[1] + 'h' + w.toFixed(1) + 'v' + h.toFixed(1) + 'h' + (-w).toFixed(1) + 'Z' : ''));
      poserRect(selOmbre, Z0[0], Z0[1], w, h);
      poserRect(selCadre, Z0[0], Z0[1], w, h);
      selCote.style.setProperty('display', w > 30 ? 'inline' : 'none');
      selCote.setAttribute('transform', 'translate(' + Math.max(Z0[0], cx - 150).toFixed(1) + ' ' + (cy + 12).toFixed(1) + ')');
      selCoteTexte.textContent = Math.round(w * 2) + ' × ' + Math.round(h * 2);
      retH.setAttribute('y1', cy.toFixed(1)); retH.setAttribute('y2', cy.toFixed(1));
      retV.setAttribute('x1', cx.toFixed(1)); retV.setAttribute('x2', cx.toFixed(1));
      var lx = cx + 110 > 1600 ? cx - 110 : cx + 110, ly = cy + 110 > 1000 ? cy - 110 : cy + 110;
      loupePos.setAttribute('transform', 'translate(' + lx.toFixed(1) + ' ' + ly.toFixed(1) + ')');
      loupeImage.setAttribute('transform', 'scale(4) translate(' + (-cx).toFixed(2) + ' ' + (-cy).toFixed(2) + ')');

      // 3. La vignette : elle tombe au relâcher, le crayon s'enfonce.
      basculer(vignette, 'est-visible', p >= 0.37 && p < 0.57);
      if (crayonVignette) basculer(crayonVignette, 'est-presse', p > 0.5 && p < 0.57);

      // 4. L'éditeur : une lettre, un outil, une annotation.
      basculer(editeur, 'est-visible', p >= 0.56 && p < 0.86);
      var ordre = [
        ['surligneur', 0.58, 0.62], ['rectangle', 0.62, 0.66], ['fleche', 0.66, 0.70],
        ['masque', 0.70, 0.74], ['texte', 0.74, 0.78]
      ];
      var outil = 'selection', faites = 0;
      ordre.forEach(function (o) {
        if (p >= o[1]) outil = o[0];
        if (p >= o[2]) faites++;
      });
      if (p >= 0.78) outil = 'selection';
      activerOutil(outil);
      var t;
      t = sortie(segment(p, 0.58, 0.61));
      a.surligneur.setAttribute('width', (684 * t).toFixed(1));
      t = sortie(segment(p, 0.62, 0.65));
      a.rectangle.style.setProperty('stroke-dasharray', '100');
      a.rectangle.style.setProperty('stroke-dashoffset', (100 * (1 - t)).toFixed(2));
      a.rectangle.style.setProperty('visibility', t > 0 ? 'visible' : 'hidden');
      t = sortie(segment(p, 0.66, 0.69));
      a.flecheCorps.style.setProperty('stroke-dasharray', '100');
      a.flecheCorps.style.setProperty('stroke-dashoffset', (100 * (1 - t)).toFixed(2));
      a.fleche.style.setProperty('visibility', t > 0 ? 'visible' : 'hidden');
      a.flecheTete.style.setProperty('visibility', t >= 1 ? 'visible' : 'hidden');
      t = sortie(segment(p, 0.70, 0.73));
      a.masque.setAttribute('width', (420 * t).toFixed(1));
      t = segment(p, 0.74, 0.77);
      var n = Math.round(texteComplet.length * t);
      if (a.texte.textContent.length !== n) a.texte.textContent = texteComplet.slice(0, n);
      if (etatAnnotations && essaiTextes) {
        var compte = faites === 1 ? essaiTextes.getAttribute('data-msg-une') : essaiTextes.getAttribute('data-msg-plusieurs').replace('{n}', faites);
        if (etatAnnotations.textContent !== compte) etatAnnotations.textContent = compte;
      }
      basculer(copier, 'est-presse', p > 0.82 && p < 0.86);

      // 5. La bibliothèque : la capture arrive en tête, avec sa provenance.
      basculer(biblio, 'est-visible', p >= 0.86);

      // Le texte des étapes et le rail.
      var e = etapeDe(p);
      etapes.forEach(function (li, i) { basculer(li, 'est-courante', i + 1 === e); });
      compteur.forEach(function (c, i) { basculer(c, 'est-fait', i + 1 < e); basculer(c, 'est-courant', i + 1 === e); });
      return e;
    }

    var attente = false;
    function planifier() { if (!attente) { attente = true; requestAnimationFrame(image); } }
    function image() {
      attente = false;
      var r = chaine.getBoundingClientRect();
      var course = r.height - innerHeight;
      var p = course > 0 ? borne(-r.top / course, 0, 1) : 0;
      var e = 0;
      if (r.bottom > -innerHeight && r.top < innerHeight * 2) {
        if (Math.abs(p - dernier) > 0.0004) { e = rendre(p); dernier = p; }
        else e = etapeDe(p);
      }
      railIndex(r, e || etapeDe(p));
    }

    function railIndex(r, e) {
      if (!index) return;
      var s = essaiSection ? essaiSection.getBoundingClientRect() : null;
      var milieu = innerHeight / 2;
      var dedans = r.top <= milieu && (s ? s.bottom >= milieu : r.bottom >= milieu);
      basculer(index, 'est-visible', dedans);
      var courant = s && s.top <= milieu ? 6 : e;
      liensIndex.forEach(function (l, i) {
        var n = i + 1;
        if (n === courant) l.setAttribute('aria-current', 'step'); else l.removeAttribute('aria-current');
        basculer(l, 'est-passe', n < courant);
      });
    }

    addEventListener('scroll', planifier, { passive: true });
    addEventListener('resize', function () { requestAnimationFrame(mesurer); });
    if (doc.fonts && doc.fonts.ready) doc.fonts.ready.then(mesurer);
    // Le moteur fixe la hauteur de l'acte au montage ; on mesure après.
    requestAnimationFrame(function () { requestAnimationFrame(mesurer); });
  }

  // ======================================================================
  // L'essai : l'écran figé, la zone, quatre outils. Rien ne quitte la page.
  // ======================================================================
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
    var groupeAnnotations = q('[data-essai-annotations]');
    var aide = q('[data-essai-aide]');
    var etat = q('[data-essai-etat]');
    var dimensions = q('[data-essai-dimensions]');
    var boutonsOutils = tous('[data-essai-outil]', racineEssai);
    var boutonsCouleurs = tous('[data-essai-couleur]', racineEssai);
    var annuler = q('[data-essai-annuler]');
    var recommencer = q('[data-essai-recommencer]');
    var msg = function (cle) { return racineEssai.getAttribute('data-msg-' + cle) || ''; };

    var zone = null, outil = 'zone', couleur = '#e5484d', geste = null, numero = 0;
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

    function dessinerZone(r) {
      voile.setAttribute('d', 'M0 0H1600V1000H0Z' + (r ? 'M' + r.x + ' ' + r.y + 'h' + r.w + 'v' + r.h + 'h' + (-r.w) + 'Z' : ''));
      var vide = { x: 0, y: 0, w: 0, h: 0 };
      poser(ombre, r || vide); poser(cadreZone, r || vide); poser(clip, r || vide);
      coteZone.style.setProperty('display', r && r.w > 40 ? 'inline' : 'none');
      if (r) {
        coteZone.setAttribute('transform', 'translate(' + Math.max(r.x, r.x + r.w - 150).toFixed(1) + ' ' + Math.min(r.y + r.h + 12, 962).toFixed(1) + ')');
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

    function toutEffacer(message) {
      zone = null; geste = null;
      annotations.forEach(function (a) { a.el.remove(); if (a.filtre) a.filtre.remove(); });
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
        el = el || element('line', { 'stroke-width': 34, 'stroke-opacity': 0.45, stroke: couleur === '#e5484d' ? '#ffd60a' : couleur });
        el.setAttribute('x1', a[0]); el.setAttribute('y1', a[1]); el.setAttribute('x2', b[0]); el.setAttribute('y2', b[1]);
      } else if (nom === 'fleche') {
        el = el || element('path', { fill: 'none', 'stroke-width': 7, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', stroke: couleur });
        var dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1;
        var ux = -dx / l, uy = -dy / l, L = Math.min(32, l * 0.45), c = Math.cos(0.61), s = Math.sin(0.61);
        var b1 = [b[0] + L * (ux * c - uy * s), b[1] + L * (ux * s + uy * c)];
        var b2 = [b[0] + L * (ux * c + uy * s), b[1] + L * (-ux * s + uy * c)];
        el.setAttribute('d', 'M' + a.join(' ') + 'L' + b.join(' ') + 'M' + b1.join(' ') + 'L' + b.join(' ') + 'L' + b2.join(' '));
      } else if (nom === 'masque') {
        var r = rect(a, b);
        if (!el) {
          var id = 'essai-mosaique-' + (++numero);
          filtre = element('filter', { id: id, filterUnits: 'userSpaceOnUse', primitiveUnits: 'userSpaceOnUse' });
          filtre.appendChild(element('feGaussianBlur', { in: 'SourceGraphic', stdDeviation: 7, result: 'flou' }));
          filtre.appendChild(element('feFlood', { width: 2, height: 2, 'flood-color': '#000' }));
          filtre.appendChild(element('feComposite', { width: 20, height: 20 }));
          filtre.appendChild(element('feTile', { result: 'grille' }));
          filtre.appendChild(element('feComposite', { in: 'flou', in2: 'grille', operator: 'in' }));
          filtre.appendChild(element('feMorphology', { operator: 'dilate', radius: 9 }));
          defs.appendChild(filtre);
          el = element('g', {});
          el.appendChild(element('rect', { fill: '#e6eaf1' }));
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
        (outil === 'masque' ? groupeMasques : groupeAnnotations).appendChild(f.el);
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
      if (Math.hypot(b[0] - g.a[0], b[1] - g.a[1]) < 10) { g.el.remove(); if (g.filtre) g.filtre.remove(); return; }
      annotations.push({ el: g.el, filtre: g.filtre });
      compter();
    }
    toile.addEventListener('pointerup', finir);
    toile.addEventListener('pointercancel', function () {
      if (geste && geste.el) geste.el.remove();
      geste = null;
    });

    boutonsOutils.forEach(function (b) {
      b.addEventListener('click', function () { choisirOutil(b.getAttribute('data-essai-outil')); });
    });
    boutonsCouleurs.forEach(function (b) {
      b.addEventListener('click', function () {
        couleur = b.getAttribute('data-essai-couleur');
        boutonsCouleurs.forEach(function (o) { o.setAttribute('aria-pressed', String(o === b)); });
      });
    });
    annuler.addEventListener('click', function () {
      var a = annotations.pop();
      if (a) { a.el.remove(); if (a.filtre) a.filtre.remove(); }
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
        if (geste) { if (geste.el) geste.el.remove(); geste = null; dessinerZone(zone); }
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
      var parLettre = { f: 'fleche', r: 'rectangle', s: 'surligneur', m: 'masque' }[String(cle).toLowerCase()];
      if (parLettre && zone) { choisirOutil(parLettre); ev.preventDefault(); }
    });

    toutEffacer();
  }
})();
