// Le HTML contient le guide complet. Les filtres et la fiche ouverte sont dans l’URL.
(() => {
  const trouver = s => document.querySelector(s);
  const tous = s => Array.from(document.querySelectorAll(s));
  const articles = tous('.etape-guide');
  const liens = tous('#plan a');
  const recherche = trouver('.recherche-guide input');
  const filtres = tous('[data-filtre]');
  const resultats = trouver('#resultats');
  const liste = trouver('.liste-resultats');
  const menu = trouver('.ouvrir-plan');
  const index = trouver('.index-guide');
  const actions = trouver('.actions-guide');
  const suite = trouver('.suite-guide');
  const titre = document.title;
  const normaliser = s => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[-’']/g, ' ');
  const sujets = articles.map((article, i) => {
    const lien = liens[i];
    const nom = article.querySelector('h2').textContent;
    const extrait = article.querySelector('.explication p, .explication li').textContent;
    const contenu = article.querySelector('.explication').textContent;
    const groupe = lien.closest('details').querySelector('summary').textContent;
    return { article, lien, nom, extrait, mots: normaliser([nom, groupe, contenu].join(' ')) };
  });

  // Un ancien favori ?v=essai doit encore ouvrir la fiche une fois publiée.
  const versions = new Set(articles.map(a => a.dataset.version));
  trouver('.recherche-guide [role="group"]').hidden = versions.size < 2;
  function replier() {
    menu.setAttribute('aria-expanded', 'false');
    trouver('.sommaire').classList.remove('deplie');
  }
  menu.addEventListener('click', () => {
    const ouvert = trouver('.sommaire').classList.toggle('deplie');
    menu.setAttribute('aria-expanded', String(ouvert));
  });

  function afficher(deplacement = false) {
    const url = new URL(location.href);
    const version = url.searchParams.get('v');
    if (version !== null && (versions.size < 2 || !versions.has(version))) {
      url.searchParams.delete('v');
      history.replaceState(null, '', url);
    }
    const filtre = url.searchParams.get('v') || 'tout';
    const termes = normaliser(recherche.value.trim()).split(/\s+/);
    const selection = sujets.filter(({ article }) => !['essai', 'stable'].includes(filtre) || article.dataset.version === filtre);
    const actif = selection.find(({ article }) => '#' + article.id === url.hash);
    const fiche = actif || (url.searchParams.has('q') || url.searchParams.has('v') ? null : sujets[0]);
    tous('.langues a').forEach(a => { a.search = fiche ? '' : url.search; a.hash = fiche ? fiche.article.id : ''; });
    document.title = fiche ? fiche.nom + ' · ' + titre : titre;
    filtres.forEach(b => b.setAttribute('aria-pressed', String(b.dataset.filtre === filtre)));
    resultats.hidden = !!fiche;
    actions.hidden = suite.hidden = !fiche;
    for (const sujet of sujets) {
      const courant = sujet === fiche;
      sujet.article.hidden = !courant;
      sujet.lien.hidden = !selection.includes(sujet);
      if (courant) sujet.lien.setAttribute('aria-current', 'location');
      else sujet.lien.removeAttribute('aria-current');
    }
    tous('#plan details').forEach(d => {
      d.hidden = !d.querySelector('a:not([hidden])');
      if (fiche) d.open = d.contains(fiche.lien);
    });
    if (fiche) {
      const position = selection.indexOf(fiche);
      for (const [selecteur, voisin] of [['[data-avant]', selection[position - 1]], ['[data-apres]', selection[position + 1]]]) {
        const a = trouver(selecteur);
        a.hidden = !voisin;
        if (voisin) {
          a.href = voisin.lien.hash;
          a.replaceChildren(a.firstElementChild, ...voisin.lien.cloneNode(true).childNodes);
        }
      }
      const plan = trouver('#plan');
      const rect = fiche.lien.getBoundingClientRect();
      if (rect.bottom > plan.getBoundingClientRect().bottom || rect.top < plan.getBoundingClientRect().top) {
        plan.scrollTop += rect.top - plan.getBoundingClientRect().top - 80;
      }
    } else {
      const matches = selection.filter(s => termes.every(mot => s.mots.includes(mot)));
      liste.replaceChildren(...matches.map(s => {
        const a = s.lien.cloneNode(true);
        const description = document.createElement('small');
        description.textContent = s.extrait;
        a.appendChild(description);
        return a;
      }));
      resultats.querySelector('h2 span').textContent = '(' + matches.length + ')';
      resultats.querySelector('p').hidden = matches.length > 0;
    }
    if (deplacement) {
      replier();
      (fiche ? fiche.article : resultats).querySelector('h2').focus({ preventScroll: true });
      window.scrollTo(0, 0);
    }
  }

  function ouvrir(url, deplacement, remplacer = false) {
    if (url.href !== location.href) history[remplacer ? 'replaceState' : 'pushState'](null, '', url);
    afficher(deplacement);
  }
  function chercher(filtre, deplacement, remplacer = false) {
    const url = new URL(location.href);
    url.hash = '';
    url.searchParams.set('q', recherche.value);
    if (filtre === 'tout') url.searchParams.delete('v');
    else url.searchParams.set('v', filtre);
    ouvrir(url, deplacement, remplacer);
  }
  const filtreActif = () => trouver('[data-filtre][aria-pressed="true"]').dataset.filtre;
  filtres.forEach(b => b.addEventListener('click', () => chercher(b.dataset.filtre, false)));
  recherche.addEventListener('input', () => chercher(filtreActif(), false, !resultats.hidden));
  index.addEventListener('click', () => { recherche.value = ''; chercher('tout', true); });
  trouver('[data-effacer]').addEventListener('click', () => {
    recherche.value = '';
    chercher('tout', false);
    recherche.focus();
  });
  document.addEventListener('keydown', e => {
    if (e.key.toLowerCase() === 'k' && (e.ctrlKey || e.metaKey) && !e.altKey) {
      e.preventDefault();
      recherche.focus();
      recherche.select();
    } else if (e.key === 'Escape' && menu.getAttribute('aria-expanded') === 'true') {
      replier();
      menu.focus();
    } else if (e.key === 'Enter' && e.target === recherche && !resultats.hidden) {
      liste.firstElementChild?.click();
    }
  });
  trouver('.guide').addEventListener('click', e => {
    const a = e.target.closest('a[href^="#"]');
    if (!a || e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    const cible = sujets.find(s => s.lien.hash === a.hash);
    if (!cible) return;
    e.preventDefault();
    const url = new URL(location.href);
    url.hash = a.hash;
    url.searchParams.delete('q');
    if (filtreActif() !== cible.article.dataset.version) url.searchParams.delete('v');
    recherche.value = '';
    ouvrir(url, true);
  });
  function relire() {
    recherche.value = new URL(location.href).searchParams.get('q') || '';
    afficher();
  }
  window.addEventListener('popstate', relire);
  window.addEventListener('hashchange', relire);

  // Un lien ordinaire vers le PNG reste utilisable sans dialogue ni JavaScript.
  const vue = trouver('.agrandissement');
  if (vue.showModal) {
    tous('.illustration').forEach(lien => lien.addEventListener('click', e => {
      if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
      e.preventDefault();
      const image = lien.querySelector('img').cloneNode();
      vue.querySelector('h2').textContent = image.alt;
      image.loading = 'eager';
      image.alt = ''; // Le titre du dialogue reprend déjà la description.
      vue.append(image);
      vue.addEventListener('close', () => image.remove(), { once: true });
      vue.querySelector('a').href = lien.href;
      vue.showModal();
    }));
    vue.addEventListener('click', e => { if (e.target === vue) vue.close(); });
  }

  trouver('[data-imprimer]').addEventListener('click', () => window.print());
  const copier = trouver('[data-lien]');
  const libelle = copier.querySelector('span');
  const initial = libelle.textContent;
  let attente;
  copier.addEventListener('click', async () => {
    const lien = new URL(location.href);
    lien.search = '';
    lien.hash = trouver('.etape-guide:not([hidden])').id;
    try {
      await navigator.clipboard.writeText(lien.href);
      libelle.textContent = copier.dataset.copie;
      clearTimeout(attente);
      attente = setTimeout(() => { libelle.textContent = initial; }, 1800);
    } catch {
      // Un aperçu sur le réseau local en HTTP n’a pas accès au presse-papiers.
      window.prompt(copier.dataset.manuel, lien.href);
    }
  });
  relire();
  trouver('.recherche-guide').hidden = index.hidden = false;
  document.documentElement.classList.add('manuel-actif');
})();
