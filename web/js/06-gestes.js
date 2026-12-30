// Gestes sur la carte : souris, doigt et stylet par les mêmes événements.
const doigts = new Map();
let geste = null;
const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
function surSegment(p, a, b) { const l = dist(a, b) ** 2 || 1, t = Math.max(0, Math.min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l)); return dist(p, [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]); }
function viser(p, large) {
  const k = large ? 1.7 : 1, P = etat.sommets.map((s) => versEcran([s.x, s.y]));
  const i = P.findIndex((s) => dist(s, p) < 12 * k); if (i >= 0) return { type: "sommet", i };
  if (!plan || trace) return null;
  const r = plan.raccords.findIndex((q, j) => q.r > 0 && poigneeVisible(j) && dist(poigneeRayon(j), p) < 10 * k); if (r >= 0) return { type: "rayon", i: r };
  const e = etiquettes.find((q) => Math.abs(q.x - p[0]) < q.l / 2 + 2 && Math.abs(q.y - p[1]) < 12 * k); if (e) return { type: "pente", i: e.cote };
  const c = P.findIndex((s, j) => j > 0 && surSegment(p, P[j - 1], s) < 7 * k); if (c > 0) return { type: "cote", i: c - 1 };
  if (complet()) {
    const A = plan.stations.map((s) => ecranLocal(s.q[3])), j = A.findIndex((s, n) => n > 0 && surSegment(p, A[n - 1], s) < 9 * k);
    if (j > 0) return { type: "cote", i: plan.pentes.find((q) => q.s1 >= plan.stations[j].s - 0.01).cote };
  }
  return null;
}
const point = (e) => [e.clientX, e.clientY];
toile.addEventListener("pointerdown", (e) => {
  if (e.button > 0 && e.button !== 1) return;
  toile.setPointerCapture(e.pointerId); doigts.set(e.pointerId, point(e));
  if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
  montrerLieux(null); ouvrirCalques(false); ouvrirAlertes(false);
  if (doigts.size === 2) { if (geste && geste.bouge && geste.cible) valider(); const [a, b] = [...doigts.values()]; geste = { pince: true, d: dist(a, b), z: vue.z, m: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }; return; }
  if (doigts.size > 2) return;
  geste = { p0: point(e), p: point(e), cible: e.button === 1 ? null : viser(point(e), e.pointerType !== "mouse"), bouge: false };
});
toile.addEventListener("pointermove", (e) => {
  const p = point(e);
  if (!doigts.has(e.pointerId)) { if (e.pointerType !== "touch") survoler(p); return; }
  doigts.set(e.pointerId, p);
  if (!geste) return;
  if (geste.pince) {
    if (doigts.size < 2) return;
    const [a, b] = [...doigts.values()], m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], r = parPixel();
    vue.x -= (m[0] - geste.m[0]) * r; vue.y += (m[1] - geste.m[1]) * r; geste.m = m; zoomer(m, geste.z + Math.log2(dist(a, b) / geste.d)); return;
  }
  if (!geste.bouge && dist(p, geste.p0) < (e.pointerType === "mouse" ? 3 : 8)) return;
  const c = geste.cible;
  if (!geste.bouge) {
    geste.bouge = true;
    // Tirer l'axe entre deux sommets en ajoute un.
    if (c && c.type === "cote") { etat.sommets.splice(c.i + 1, 0, {}); if (etat.sommets[c.i].p !== undefined) delete etat.sommets[c.i].p; c.type = "sommet"; c.i++; choix = null; }
  }
  if (c && c.type === "sommet") { const [x, y] = deEcran(p); const s = etat.sommets[c.i]; if (s.x === undefined) Object.assign(s, { x, y }); geste.vers = { s, x, y }; recalculer(); }
  else if (c && c.type === "rayon") {
    const { s, m, f } = bissectrice(c.i), d = (q) => (q[0] - s[0]) * m[0] + (q[1] - s[1]) * m[1];
    if (geste.r0 === undefined) geste.r0 = plan.raccords[c.i].r;
    etat.sommets[c.i].r = Math.max(plan.r_min, Math.min(5000, Math.round(geste.r0 + (d(p) - d(geste.p0)) / f))); recalculer();
  } else { const r = parPixel(); vue.x -= (p[0] - geste.p[0]) * r; vue.y += (p[1] - geste.p[1]) * r; vueChangee(); }
  geste.p = p;
});
function relacher(e) {
  if (!doigts.delete(e.pointerId)) return;
  const g = geste; if (g && g.pince) { if (!doigts.size) { geste = null; enregistrer(); } return; }
  if (calcul) { cancelAnimationFrame(calcul); calcul = 0; calculer(); }
  geste = null; if (!g || e.type === "pointercancel") return;
  const c = g.cible;
  if (g.bouge) { if (c && c.type !== "pente") { if (c.type === "rayon") calculer(); valider(); if (choix && c.type === "sommet") choisir({ type: "sommet", i: c.i }); } else enregistrer(); return; }
  if (trace) { poser(g.p0, c); return; }
  choisir(c ? { type: c.type === "pente" || c.type === "cote" ? "cote" : "sommet", i: c.i } : null);
}
toile.addEventListener("pointerup", relacher); toile.addEventListener("pointercancel", relacher);
// Sans cela, un panneau ouvert par le toucher recevrait aussi le clic qui le suit.
toile.addEventListener("touchend", (e) => e.preventDefault(), { passive: false });
// En tracé : un sommet par toucher ; retoucher le dernier termine.
function poser(p, cible) {
  if (cible) { if (cible.i === etat.sommets.length - 1 && cible.i > 0) tracer(false); return; }
  if (vue.z < Z_RELIEF) { zoomer(p, Math.min(vue.z + 2, 16.5)); return; }
  const [x, y] = deEcran(p); survol = null; etat.sommets.push({ x, y }); calculer();
  if (tropCourt()) { etat.sommets.pop(); const m = `Trop près : le rayon minimal de ${nb(plan.r_min)} m ne passe pas`; calculer(); signaler(m); return; }
  valider();
}
function survoler(p) {
  if (trace) { if (!etat.sommets.length) return; const [x, y] = deEcran(p); survol = dist(versEcran([etat.sommets.at(-1).x, etat.sommets.at(-1).y]), p) > 12 ? { x, y } : null; recalculer(); return; }
  toile.classList.toggle("prise", !!viser(p));
}
toile.addEventListener("pointerleave", () => { if (survol && !doigts.size) { survol = null; recalculer(); } });
toile.addEventListener("wheel", (e) => { e.preventDefault(); zoomer(point(e), vue.z - e.deltaY * (e.deltaMode ? 0.05 : e.ctrlKey ? 0.01 : 0.002)); }, { passive: false });
window.addEventListener("keydown", (e) => {
  const champ = e.target.closest && e.target.closest("input, select");
  if ((e.ctrlKey || e.metaKey) && !champ) { const k = e.key.toLowerCase(); if (k === "z") { e.preventDefault(); e.shiftKey ? retablir() : annuler(); } else if (k === "y") { e.preventDefault(); retablir(); } return; }
  if (champ) return;
  if (e.key === "Escape" || (e.key === "Enter" && trace)) { if (trace) tracer(false); else choisir(null); ouvrirCalques(false); ouvrirAlertes(false); }
  else if ((e.key === "Delete" || e.key === "Backspace") && choix && choix.type === "sommet") supprimerSommet(choix.i);
});
