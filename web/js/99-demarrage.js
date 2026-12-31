// Démarrage.
function redimensionner() {
  DPR = Math.min(window.devicePixelRatio || 1, 2.5); W = toile.clientWidth; H = toile.clientHeight;
  toile.width = Math.round(W * DPR); toile.height = Math.round(H * DPR); placer(); majProfil(); dessiner();
}
(async function () {
  try {
    const s = JSON.parse(localStorage.getItem("vrd-issimo"));
    if (s) { Object.assign(vue, s.vue); Object.assign(calques, s.calques); for (const k of ["sommets", "passages", "sections"]) etat[k] = s.etat[k] || [];
      // Anciennes sections, aux deux sens et aux deux côtés : un réglage par talus.
      etat.sections = etat.sections.flatMap((r) => (r.en || !(r.deblai && r.remblai) ? [r] : [0, 1].filter((c) => (c ? r.droite : r.gauche)).flatMap((c) => NATURES.map((n) => ({ gauche: !c, droite: !!c, [n]: r[n], de: r.de, a: r.a }))))); Object.assign(etat.tabulation, s.etat.tabulation); Object.assign(etat.reglages, s.etat.reglages);
      // Projets d'avant les couches : une seule épaisseur.
      const e = etat.reglages.structure; if (e !== undefined) { if (!s.etat.reglages.couches) etat.reglages.couches = [{ nom: "GNT 0/31,5", e, large: true }]; delete etat.reglages.structure; } }
    const v = VOIES[etat.reglages.voie]; if (!v.vitesses.includes(etat.reglages.vitesse)) etat.reglages.vitesse = v.vitesse;
  } catch (e) { /* première visite ou stockage indisponible */ }
  ouvrirReglages(innerWidth > 1100); montrerProfil("long"); majCalques(); majReglages();
  new ResizeObserver(redimensionner).observe(toile); redimensionner();
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => { majProfil(); if (EN3D) vue3.suivre(); });
  try { await Moteur.charger(); } catch (e) { $("#invite").hidden = false; $("#invite").textContent = "Ce navigateur ne peut pas lancer le moteur de calcul"; return; }
  calculer(); valider();
})();
