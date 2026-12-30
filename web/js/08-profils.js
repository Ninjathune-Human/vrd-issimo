// Profil en long et profil en travers : mêmes traits, terrain, projet, déblai, remblai.
const cLong = $("#long"), cTravers = $("#travers");
let echelle = null, vueProfil = "long";
function preparer(c) {
  const w = c.clientWidth, h = c.clientHeight; if (!w || !h) return null;
  if (c.width !== Math.round(w * DPR) || c.height !== Math.round(h * DPR)) { c.width = Math.round(w * DPR); c.height = Math.round(h * DPR); }
  const g = c.getContext("2d"); g.setTransform(DPR, 0, 0, DPR, 0, 0); g.clearRect(0, 0, w, h); g.lineJoin = g.lineCap = "round"; return { g, w, h };
}
const couleur = (n) => getComputedStyle(document.documentElement).getPropertyValue("--" + n).trim();
const pasRond = (v) => { const p = 10 ** Math.floor(Math.log10(v)); return [1, 2, 5, 10].map((m) => m * p).find((q) => q >= v); };
const ligneDe = (g, L) => { g.beginPath(); L.forEach((p, i) => (i ? g.lineTo(...p) : g.moveTo(...p))); };
// Surface entre deux lignes de mêmes abscisses, d'un côté du projet puis de l'autre.
function entre(g, haut, bas, h) {
  for (const [nom, clip] of [["deblai", true], ["remblai", false]]) {
    g.save(); g.beginPath(); bas.forEach((p, i) => (i ? g.lineTo(...p) : g.moveTo(...p))); g.lineTo(bas.at(-1)[0], clip ? -h : 2 * h); g.lineTo(bas[0][0], clip ? -h : 2 * h); g.closePath(); g.clip();
    g.beginPath(); [...haut, ...[...bas].reverse()].forEach((p, i) => (i ? g.lineTo(...p) : g.moveTo(...p))); g.fillStyle = couleur(nom); g.globalAlpha = 0.55; g.fill("evenodd"); g.restore();
  }
}
function graduer(g, w, h, z0, z1, Y, gauche) {
  const pas = pasRond((z1 - z0) / Math.max(2, h / 40)); g.font = police(11, 500); g.textBaseline = "middle"; g.textAlign = "right"; g.strokeStyle = couleur("filet"); g.lineWidth = 1;
  for (let z = Math.ceil(z0 / pas) * pas; z <= z1 + 1e-9; z += pas) { const y = Math.round(Y(z)) + 0.5; g.beginPath(); g.moveTo(gauche, y); g.lineTo(w, y); g.stroke(); g.fillStyle = couleur("texte-2"); g.fillText(nb(z, pas < 1 ? 1 : 0), gauche - 6, y); }
}
function dessinerLong() {
  const f = preparer(cLong); echelle = null; if (!f || !complet()) return;
  const { g, w, h } = f, S = plan.stations, g0 = 48, d0 = w - 20, haut = 26, bas = h - 22, Z = S.flatMap((s) => [s.z, s.tn]).concat(plan.noeuds.map((n) => n.z));
  let z0 = Math.min(...Z), z1 = Math.max(...Z); if (z1 - z0 < 4) { const m = (z0 + z1) / 2; z0 = m - 2; z1 = m + 2; }
  if (geste2) [z0, z1] = geste2.z; // l'échelle ne bouge pas sous le doigt
  const X = (s) => g0 + s / plan.longueur * (d0 - g0), Y = (z) => bas - (z - z0) / (z1 - z0) * (bas - haut);
  echelle = { X, Y, S: (x) => Math.max(0, Math.min(plan.longueur, (x - g0) / (d0 - g0) * plan.longueur)), Z: (y) => z0 + (bas - y) / (bas - haut) * (z1 - z0), z: [z0, z1] };
  graduer(g, d0, h, z0, z1, Y, g0);
  const tn = S.map((s) => [X(s.s), Y(s.tn)]), pr = S.map((s) => [X(s.s), Y(s.z)]);
  entre(g, tn, pr, h);
  ligneDe(g, tn); g.strokeStyle = couleur("terrain"); g.lineWidth = 1.5; g.stroke(); ligneDe(g, pr); g.strokeStyle = couleur("projet"); g.lineWidth = 2; g.stroke();
  // Abscisses
  g.fillStyle = couleur("texte-2"); g.textAlign = "center"; g.textBaseline = "alphabetic"; g.font = police(11, 500); const pas = pasRond(plan.longueur / Math.max(2, (d0 - g0) / 90));
  for (let s = 0; s <= plan.longueur; s += pas) g.fillText(nb(s) + " m", X(s) + (s ? 0 : 8), h - 7);
  // Pentes
  for (const p of plan.pentes) {
    const l = X(p.s1) - X(p.s0); if (l < 44) continue; const choisie = choix && choix.type === "cote" && choix.i === p.cote;
    g.font = police(12, p.impose || choisie ? 700 : 500); g.fillStyle = p.forte ? couleur("alerte") : p.impose || choisie ? couleur("accent") : couleur("texte"); g.fillText((p.p < 0 ? "−" : "") + nb(Math.abs(100 * p.p), 1) + " %", (X(p.s0) + X(p.s1)) / 2, 15);
    g.beginPath(); g.moveTo(X(p.s1), 6); g.lineTo(X(p.s1), 20); g.strokeStyle = couleur("filet"); g.lineWidth = 1; g.stroke();
  }
  for (const n of plan.noeuds) {
    if (n.sommet === null || (trace && n.sommet >= etat.sommets.length)) continue; const fixe = etat.sommets[n.sommet].z !== undefined, pris = choix && choix.type === "sommet" && choix.i === n.sommet;
    g.beginPath(); g.arc(X(n.s), Y(n.z), 6, 0, 2 * Math.PI); g.fillStyle = fixe || pris ? couleur("accent") : "#FFF"; g.fill(); g.strokeStyle = fixe || pris ? "#FFF" : "#171C1A"; g.lineWidth = 2; g.stroke();
  }
  if (curseur !== null) {
    const c = surAxe(curseur), x = X(curseur), t = `Projet ${nb(c.z, 2)}   Terrain ${nb(c.tn, 2)}`; g.beginPath(); g.moveTo(x, haut - 4); g.lineTo(x, bas); g.strokeStyle = couleur("accent"); g.lineWidth = 1.5; g.stroke();
    g.font = police(12); const l = g.measureText(t).width, a = Math.max(g0 + l / 2 + 8, Math.min(d0 - l / 2 - 8, x)); g.beginPath(); g.roundRect(a - l / 2 - 8, bas - 24, l + 16, 22, 6); g.fillStyle = couleur("plein"); g.fill(); g.fillStyle = couleur("texte"); g.fillText(t, a, bas - 9);
  }
}
function dessinerTravers() {
  const f = preparer(cTravers); if (!f || !complet()) return;
  const t = Moteur.appeler("travers_json", { s: curseur === null ? plan.longueur / 2 : curseur }); if (!t) return;
  const { g, w, h } = f, g0 = 44, d0 = w - 14, haut = 26, bas = h - 8, D = [...t.tn, ...t.projet].map((p) => p[0]), Zs = [...t.tn, ...t.projet, ...t.arase].map((p) => p[1]);
  const x0 = Math.min(...D), x1 = Math.max(...D), z0 = Math.min(...Zs), z1 = Math.max(...Zs), e = Math.min((d0 - g0) / (x1 - x0), (bas - haut) / Math.max(1, z1 - z0)); // même échelle dans les deux sens
  const mx = (x0 + x1) / 2, mz = (z0 + z1) / 2, X = (d) => (g0 + d0) / 2 + (d - mx) * e, Y = (z) => (haut + bas) / 2 - (z - mz) * e, demi = (bas - haut) / 2 / e;
  graduer(g, d0, h, mz - demi, mz + demi, Y, g0);
  const P = (L) => L.map((p) => [X(p[0]), Y(p[1])]), dans = t.tn.filter((p) => p[0] > t.projet[0][0] && p[0] < t.projet[6][0]);
  entre(g, P([t.projet[0], ...dans, t.projet[6]]), P(t.arase), h);
  ligneDe(g, P(t.tn)); g.strokeStyle = couleur("terrain"); g.lineWidth = 1.5; g.stroke(); ligneDe(g, P(t.projet)); g.strokeStyle = couleur("projet"); g.lineWidth = 2; g.stroke();
  g.beginPath(); g.setLineDash([10, 4, 2, 4]); g.moveTo(X(0), haut); g.lineTo(X(0), bas); g.strokeStyle = couleur("texte-2"); g.lineWidth = 1; g.stroke(); g.setLineDash([]);
  g.fillStyle = couleur("texte"); g.font = police(12); g.textAlign = "center"; g.fillText(`Profil à ${nb(t.s)} m`, (g0 + d0) / 2, 15);
}
function majProfil() {
  const b = $("#profil"), vu = !!complet(); if (b.hidden === vu) { b.hidden = !vu; placer(); } majVues(); if (!vu) { quitter3D(); return; }
  if (curseur !== null && curseur > plan.longueur) curseur = null;
  const v = plan.volumes, eq = Math.abs(v.solde) <= Math.max(0.5, 0.004 * (v.deblai + v.remblai));
  $("#v-long").textContent = nb(plan.longueur) + " m"; $("#v-deblai").textContent = nb(v.deblai) + " m³"; $("#v-remblai").textContent = nb(v.remblai) + " m³";
  $("#l-solde").textContent = eq ? "Terres équilibrées" : v.solde > 0 ? "Excédent" : "Manque"; $("#v-solde").textContent = eq ? "" : nb(Math.abs(v.solde)) + " m³";
  const A = plan.alertes, n = $("#b-alertes"); n.hidden = !A.length; if (!A.length) ouvrirAlertes(false);
  n.firstElementChild.textContent = `${A.length} point${A.length > 1 ? "s" : ""} à revoir`;
  if (!$("#alertes").hidden) remplirAlertes();
  dessinerLong(); dessinerTravers();
}
function remplirAlertes() {
  $("#alertes").textContent = "";
  for (const a of plan.alertes) $("#alertes").append(creer("button", { type: "button", onclick: () => { curseur = a.s; const c = surAxe(a.s), p = deLocal(c.p); if (EN3D) { vue3.aller({ x: c.p[0], y: c.p[1], z: c.z }, 400); vue3.marquer(); majProfil(); return; } vue.x = p[0]; vue.y = p[1] - $("#profil").offsetHeight / 2 * parPixel(); vueChangee(); majProfil(); } }, a.texte, creer("span", { textContent: nb(a.s) + " m" })));
}
function ouvrirAlertes(oui) { $("#alertes").hidden = !oui; $("#b-alertes").setAttribute("aria-expanded", String(oui)); if (oui) remplirAlertes(); }
$("#b-alertes").addEventListener("click", () => ouvrirAlertes($("#alertes").hidden));
$("#b-profil").addEventListener("click", () => { const c = $("#profil-corps"); c.hidden = !c.hidden; $("#b-profil").setAttribute("aria-expanded", String(!c.hidden)); placer(); majProfil(); });
function montrerProfil(v) { vueProfil = v; for (const b of $("#vue-profil").children) b.setAttribute("aria-pressed", String(b.dataset.v === v)); cLong.classList.toggle("vu", v === "long"); cTravers.classList.toggle("vu", v === "travers"); majProfil(); }
$("#vue-profil").addEventListener("click", (e) => { if (e.target.dataset.v) montrerProfil(e.target.dataset.v); });
function placer() { document.documentElement.style.setProperty("--bas", $("#profil").hidden ? "0px" : $("#profil").offsetHeight + 12 + "px"); }

// Le profil montré se voit aussi sur le plan ou en 3D.
function suivreCurseur() { if (EN3D) { vue3.marquer(); vue3.rendre(); } else redessiner(); }
// Sur le profil en long : promener le curseur, tirer un sommet pour imposer son altitude, toucher une pente pour la choisir.
let geste2 = null;
const ici = (e) => { const r = cLong.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
const noeudA = (p, k) => plan.noeuds.find((n) => n.sommet !== null && dist([echelle.X(n.s), echelle.Y(n.z)], p) < k);
cLong.addEventListener("pointerdown", (e) => { if (!echelle || trace) return; const p = ici(e), n = noeudA(p, e.pointerType === "mouse" ? 11 : 22); cLong.setPointerCapture(e.pointerId); geste2 = { p0: p, n: n ? n.sommet : null, z: echelle.z, bouge: false }; if (!n) { curseur = echelle.S(p[0]); majProfil(); suivreCurseur(); } });
cLong.addEventListener("pointermove", (e) => {
  if (!echelle) return; const p = ici(e);
  if (geste2 && geste2.n !== null) { if (!geste2.bouge && dist(p, geste2.p0) < 4) return; geste2.bouge = true; etat.sommets[geste2.n].z = Math.round(echelle.Z(p[1]) * 100) / 100; recalculer(); return; }
  if (geste2 || e.pointerType === "mouse") { if (geste2 && dist(p, geste2.p0) > 6) geste2.bouge = true; curseur = echelle.S(p[0]); cLong.style.cursor = noeudA(p, 11) ? "ns-resize" : "default"; dessinerLong(); dessinerTravers(); suivreCurseur(); }
});
const fin2 = (e) => {
  const g = geste2; geste2 = null; if (!g || !echelle) return;
  if (g.n !== null) { if (g.bouge) { calculer(); valider(); } else choisir({ type: "sommet", i: g.n }); }
  else if (!g.bouge && ici(e)[1] < 24) choisir({ type: "cote", i: plan.pentes.find((q) => q.s1 >= echelle.S(g.p0[0])).cote });
  majProfil();
};
cLong.addEventListener("pointerup", fin2); cLong.addEventListener("pointercancel", () => { geste2 = null; });
cLong.addEventListener("pointerleave", (e) => { if (!geste2 && e.pointerType === "mouse") { curseur = null; dessinerLong(); dessinerTravers(); suivreCurseur(); } });
