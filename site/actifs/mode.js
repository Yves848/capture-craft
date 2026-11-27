/* Le mode clair ou sombre, posé avant le premier rendu : ce script se charge dans <head>,
   sans defer, pour que la page ne s'affiche jamais dans le mauvais mode.
   Sans choix gardé, la page suit le système (prefers-color-scheme, dans site.css) et le suit
   encore s'il change. Le bouton de l'en-tête bascule ; un choix égal à celui du système
   s'efface, et la page suit de nouveau le système. Chaque bascule s'annonce par l'événement
   cc-mode, pour ce qui se dessine en script (le champ de signes). */
(function () {
  'use strict';

  var doc = document;
  var racine = doc.documentElement;
  var CLE = 'cc-mode';
  var systeme = window.matchMedia ? matchMedia('(prefers-color-scheme: dark)') : { matches: false };
  racine.classList.add('js');

  function choix() {
    var v = null;
    try { v = localStorage.getItem(CLE); } catch (e) { /* stockage refusé */ }
    return v === 'dark' || v === 'light' ? v : null;
  }
  function garder(v) {
    try { if (v) localStorage.setItem(CLE, v); else localStorage.removeItem(CLE); } catch (e) { /* navigation privée */ }
  }
  function sombre() {
    var v = choix();
    return v ? v === 'dark' : systeme.matches;
  }

  function appliquer() {
    var v = choix();
    if (v) racine.setAttribute('data-mode', v); else racine.removeAttribute('data-mode');
    var estSombre = sombre();
    var bouton = doc.querySelector('[data-mode-bouton]');
    if (bouton) bouton.setAttribute('aria-pressed', String(estSombre));
    // La barre du navigateur prend le papier du mode affiché, pas celui du système.
    var metas = doc.querySelectorAll('meta[name="theme-color"]');
    for (var i = 0; i < metas.length; i++) {
      var m = metas[i];
      m.setAttribute('content', m.getAttribute(estSombre ? 'data-sombre' : 'data-clair'));
    }
    doc.dispatchEvent(new CustomEvent('cc-mode', { detail: { sombre: estSombre } }));
  }

  appliquer();
  if (systeme.addEventListener) systeme.addEventListener('change', appliquer);

  doc.addEventListener('DOMContentLoaded', function () {
    var bouton = doc.querySelector('[data-mode-bouton]');
    if (bouton) {
      bouton.addEventListener('click', function () {
        var voulu = sombre() ? 'light' : 'dark';
        garder((voulu === 'dark') === systeme.matches ? null : voulu);
        appliquer();
      });
    }
    appliquer();
  });
})();
