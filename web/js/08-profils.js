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
  for (let z = Math.ceil(z0 / pas) * pas; z <= z1 + 1e-9; z += pas) { const y = Math.round(Y(z)) + 0.5; g.beginPath(); g.moveTo(gauche, y); g.lineTo(w, y); g.stroke(); g.fillStyle = couleur("texte-2"); g.fillText(nb(z, pas < 1 ? 1 : 0), gauche - 11, y); }
}
// Altitude de la ligne rouge.
const enLong = (s) => { const S = plan.stations, j = Math.max(1, S.findIndex((q) => q.s >= s)), a = S[j - 1], b = S[j]; return a.z + (b.z - a.z) * (s - a.s) / (b.s - a.s); };
const rangTabule = (t) => (t.s === 0 || t === plan.tabulation.at(-1) ? 0 : t.passage !== null ? 1 : t.nature ? 2 : 3);
const objetDe = (n) => (n.sommet !== null ? etat.sommets[n.sommet] : n.passage !== null ? etat.passages[n.passage] : null);
function dessinerLong() {
  const f = preparer(cLong); echelle = null; if (!f || !complet()) return;
  const { g, w, h } = f, S = plan.stations, g0 = 48, d0 = w - 20, haut = 36, bas = h - 34, Z = S.flatMap((s) => [s.z, s.tn]).concat(plan.noeuds.map((n) => n.z));
  let z0 = Math.min(...Z), z1 = Math.max(...Z); if (z1 - z0 < 4) { const m = (z0 + z1) / 2; z0 = m - 2; z1 = m + 2; }
  if (geste2) [z0, z1] = geste2.z; // l'échelle ne bouge pas sous le doigt
  const X = (s) => g0 + s / plan.longueur * (d0 - g0), Y = (z) => bas - (z - z0) / (z1 - z0) * (bas - haut);
  echelle = { X, Y, S: (x) => Math.max(0, Math.min(plan.longueur, (x - g0) / (d0 - g0) * plan.longueur)), Z: (y) => z0 + (bas - y) / (bas - haut) * (z1 - z0), z: [z0, z1] };
  graduer(g, d0, h, z0, z1, Y, g0);
  // Lignes de rappel : de chaque profil tabulé au plus haut du terrain et du projet.
  g.beginPath(); for (const { s } of plan.tabulation) { const q = surAxe(s), x = X(s); g.moveTo(x, bas); g.lineTo(x, Y(Math.max(q.z, q.tn))); } g.strokeStyle = couleur("rappel"); g.lineWidth = 1; g.stroke();
  const tn = S.map((s) => [X(s.s), Y(s.tn)]), pr = S.map((s) => [X(s.s), Y(s.z)]);
  entre(g, tn, pr, h);
  ligneDe(g, tn); g.strokeStyle = couleur("terrain"); g.lineWidth = 1.5; g.stroke(); 
  // Pentes prolongées jusqu'à leur croisement, puis la ligne rouge avec ses cercles.
  g.strokeStyle = couleur("texte-2"); g.lineWidth = 1; g.setLineDash([4, 4]); for (const n of plan.noeuds) if (n.a > n.de) { ligneDe(g, [[X(n.de), Y(enLong(n.de))], [X(n.s), Y(n.zs)], [X(n.a), Y(enLong(n.a))]]); g.stroke(); } g.setLineDash([]);
  // Pentes en vert, cercles en cyan, comme sur le plan.
  const troncon = (a, b, teinte) => { ligneDe(g, [a, ...S.map((q) => q.s).filter((s) => s > a && s < b), b].map((s) => [X(s), Y(enLong(s))])); g.strokeStyle = couleur(teinte); g.lineWidth = 2.5; g.stroke(); };
  let ici = 0; for (const n of plan.noeuds) if (n.a > n.de) { troncon(ici, n.de, "droite"); troncon(n.de, n.a, "arc"); ici = n.a; } troncon(ici, plan.longueur, "droite");
  g.strokeStyle = couleur("texte"); g.lineWidth = 1.5; for (const n of plan.noeuds) if (X(n.a) - X(n.de) > 4) for (const s of [n.de, n.a]) { const y = Y(enLong(s)); g.beginPath(); g.moveTo(X(s), y - 4); g.lineTo(X(s), y + 4); g.stroke(); }
  // Profils tabulés : numéro et abscisse. Le dernier et les points de passage ont la priorité sur la place.
  g.textAlign = "center"; g.textBaseline = "alphabetic"; const pris = [];
  for (const t of [...plan.tabulation].sort((a, b) => rangTabule(a) - rangTabule(b))) {
    const x = X(t.s); g.beginPath(); g.moveTo(x, bas); g.lineTo(x, bas + 5); g.strokeStyle = couleur("texte-2"); g.lineWidth = 1; g.stroke();
    if (pris.some((q) => Math.abs(q - x) < 40)) continue; pris.push(x);
    g.font = police(11, 700); g.fillStyle = couleur(t.passage !== null ? "accent" : "texte"); g.fillText(nomProfil(t), x, bas + 17); g.font = police(11, 500); g.fillStyle = couleur("texte-2"); g.fillText(nb(t.s, Math.abs(t.s - Math.round(t.s)) > 0.05 ? 1 : 0), x, bas + 30);
  }
  // Pentes
  for (const p of plan.pentes) {
    const m = (p.s0 + p.s1) / 2, choisie = choix && choix.type === "pente" && m > choix.s0 && m < choix.s1;
    g.font = police(12, p.impose || choisie ? 700 : 500); g.fillStyle = p.forte ? couleur("alerte") : p.impose || choisie ? couleur("accent") : couleur("texte"); const texte = (p.p < 0 ? "−" : "") + nb(Math.abs(100 * p.p), 1) + " %", l = g.measureText(texte).width; if (X(p.s1) - X(p.s0) < l + (p.impose ? 24 : 10)) continue; g.fillText(texte, X(m) - (p.impose ? 7 : 0), 15);
    if (p.impose) cadenas(g, X(m) + l / 2 - 5, 4, g.fillStyle);
    g.beginPath(); g.moveTo(X(p.s1), 6); g.lineTo(X(p.s1), 20); g.strokeStyle = couleur("filet"); g.lineWidth = 1; g.stroke();
  }
  for (const n of plan.reperes) {
    const o = objetDe(n); if (!o) continue; const fixe = o.z !== undefined, pris = choix && (n.sommet !== null ? choix.type === "sommet" && choix.i === n.sommet : choix.type === "passage" && choix.i === n.passage);
    if (n.sommet === null) losange(g, [X(n.s), Y(n.z)], 7); else { g.beginPath(); g.arc(X(n.s), Y(n.z), 6, 0, 2 * Math.PI); } g.fillStyle = fixe || pris ? couleur("accent") : "#FFF"; g.fill(); g.strokeStyle = fixe || pris ? "#FFF" : "#171C1A"; g.lineWidth = 2; g.stroke();
  }
  // Rayon de chaque cercle ; les insuffisants d'abord, puis les plus longs.
  const places = [], court = (n) => n.r < 0.99 * n.min;
  for (const n of plan.noeuds.filter((n) => n.a > n.de).sort((a, b) => court(b) - court(a) || b.a - b.de - a.a + a.de)) {
    g.font = police(11, court(n) ? 700 : 600); const t = "R " + nb(n.r), l = g.measureText(t).width, x = Math.max(g0 + l / 2, Math.min(d0 - l / 2, X(n.s))), dessus = n.zs > n.z, y = Math.max(haut + 8, Math.min(bas - 4, Y(n.z) + (dessus ? -13 : 21)));
    if ((X(n.a) - X(n.de) < 10 && !court(n)) || places.some((q) => Math.abs(q.x - x) < (q.l + l) / 2 + 6 && Math.abs(q.y - y) < 13)) continue; places.push({ x, y, l });
    g.lineJoin = "round"; g.lineWidth = 2; g.strokeStyle = couleur("plein"); g.strokeText(t, x, y); g.fillStyle = couleur(court(n) ? "alerte" : "texte"); g.fillText(t, x, y);
  }
  if (curseur !== null) {
    const c = surAxe(curseur), x = X(curseur), t = `Projet ${nb(c.z, 2)}   Terrain ${nb(c.tn, 2)}`; g.beginPath(); g.moveTo(x, haut - 4); g.lineTo(x, bas); g.strokeStyle = couleur("accent"); g.lineWidth = 1.5; g.stroke();
    g.font = police(12); const l = g.measureText(t).width, a = Math.max(g0 + l / 2 + 8, Math.min(d0 - l / 2 - 8, x)); g.beginPath(); g.roundRect(a - l / 2 - 8, bas - 24, l + 16, 22, 6); g.fillStyle = couleur("plein"); g.fill(); g.fillStyle = couleur("texte"); g.fillText(t, a, bas - 9);
  }
}
// Sans curseur, le profil tabulé le plus proche du milieu.
const profilMontre = () => (curseur !== null ? curseur : plan.tabulation.reduce((m, t) => (Math.abs(t.s - plan.longueur / 2) < Math.abs(m.s - plan.longueur / 2) ? t : m)).s);
function allerProfil(s) { curseur = s; majProfil(); suivreCurseur(); }
$("#p-avant").addEventListener("click", () => { const s = profilMontre(), q = plan.tabulation.findLast((t) => t.s < s - 0.01); if (q) allerProfil(q.s); });
$("#p-apres").addEventListener("click", () => { const s = profilMontre(), q = plan.tabulation.find((t) => t.s > s + 0.01); if (q) allerProfil(q.s); });
// Tableau des profils : une ligne par profil tabulé.
const COLONNES = [["Profil", (t) => nomProfil(t)], ["Nature", (t) => t.nature], ["Abscisse", (t) => nb(t.s, 2)], ["Terrain", (t) => nb(t.tn, 2)], ["Projet", (t) => nb(t.z, 2)], ["Bord gauche", (t) => nb(stationA(t.s).q[2][2], 2)], ["Bord droit", (t) => nb(stationA(t.s).q[4][2], 2)], ["Écart", (t) => nb(t.z - t.tn, 2)], ["Pente", (t) => nb(100 * t.pente, 1) + " %"], ["Déblai m²", (t) => nb(t.deblai, 1)], ["Remblai m²", (t) => nb(t.remblai, 1)], ["Cumul déblai m³", (t) => nb(t.cumul_deblai)], ["Cumul remblai m³", (t) => nb(t.cumul_remblai)], ["Hauteur gauche", (t) => nb(t.hauteurs[0], 2)], ["Hauteur droite", (t) => nb(t.hauteurs[1], 2)]];
function remplirTableau() {
  const tete = creer("tr", {}, ...COLONNES.map(([n]) => creer("th", { textContent: n }))), ligne = (t) => { const l = creer("tr", { tabIndex: 0, className: [t.passage !== null && "passage", curseur !== null && Math.abs(curseur - t.s) < 0.01 && "pris"].filter(Boolean).join(" ") }, ...COLONNES.map(([, f]) => creer("td", { textContent: f(t) }))); l.dataset.s = t.s; return l; };
  $("#tableau").replaceChildren(creer("table", {}, creer("thead", {}, tete), creer("tbody", {}, ...plan.tabulation.map(ligne))));
}
const ligneTouchee = (e) => { const l = e.target.closest("tr[data-s]"); if (l) { allerProfil(+l.dataset.s); montrerStation(+l.dataset.s); } };
$("#tableau").addEventListener("click", ligneTouchee); $("#tableau").addEventListener("keydown", (e) => { if (e.key === "Enter") ligneTouchee(e); });
function dessinerTravers() {
  const f = preparer(cTravers); if (!f || !complet()) return;
  const t = Moteur.appeler("travers_json", { s: profilMontre() }); if (!t) return;
  // Pendant la modification d'une couche, la coupe se resserre sur la chaussée et étire les hauteurs.
  const pres = !!choix && choix.type === "couche" && t.couches.length > 0, contours = t.couches.flatMap((c) => c.contour);
  const { g, w, h } = f, g0 = 44, d0 = w - 14, haut = 26, bas = h - 8, D = (pres ? contours : [...t.tn, ...t.projet]).map((p) => p[0]), Zs = (pres ? contours : [...t.tn, ...t.projet, ...t.arase]).map((p) => p[1]);
  if (pres) { const m = 0.12 * (Math.max(...D) - Math.min(...D)); D.push(Math.min(...D) - m, Math.max(...D) + m); }
  const x0 = Math.min(...D), x1 = Math.max(...D), z0 = Math.min(...Zs), z1 = Math.max(...Zs), e = Math.min((d0 - g0) / (x1 - x0), (bas - haut) / Math.max(1, z1 - z0)); // même échelle dans les deux sens
  const etire = pres ? Math.max(1, Math.min(5, Math.floor(0.8 * (bas - haut) / (z1 - z0) / e))) : 1;
  const mx = (x0 + x1) / 2, mz = (z0 + z1) / 2, X = (d) => (g0 + d0) / 2 + (d - mx) * e, Y = (z) => (haut + bas) / 2 - (z - mz) * e * etire, demi = (bas - haut) / 2 / e / etire;
  graduer(g, d0, h, mz - demi, mz + demi, Y, g0);
  g.save(); if (pres) { g.beginPath(); g.rect(g0, haut, w - g0, bas - haut); g.clip(); }
  const P = (L) => L.map((p) => [X(p[0]), Y(p[1])]), dans = t.tn.filter((p) => p[0] > t.projet[0][0] && p[0] < t.projet[6][0]);
  entre(g, P([t.projet[0], ...dans, t.projet[6]]), P(t.arase), h);
  for (const c of t.couches) { ligneDe(g, P(c.contour)); g.closePath(); g.fillStyle = teinteCouche(c.nom); g.fill(); }
  ligneDe(g, P(t.tn)); g.strokeStyle = couleur("terrain"); g.lineWidth = 1.5; g.stroke(); ligneDe(g, P(t.projet)); g.strokeStyle = couleur("projet"); g.lineWidth = 2; g.stroke(); g.restore();
  g.beginPath(); g.setLineDash([10, 4, 2, 4]); g.moveTo(X(0), haut); g.lineTo(X(0), bas); g.strokeStyle = couleur("texte-2"); g.lineWidth = 1; g.stroke(); g.setLineDash([]);
  g.fillStyle = couleur("texte"); g.font = police(12); g.textAlign = "center"; const q = tabuleA(t.s, 0.05); g.fillText((q ? `${nomProfil(q)} à ${nb(t.s, Math.abs(t.s - Math.round(t.s)) > 0.05 ? 1 : 0)} m` : `Profil à ${nb(t.s)} m`) + (etire > 1 ? `, hauteurs × ${etire}` : ""), (g0 + d0) / 2, 17);
}
function majProfil() {
  const b = $("#profil"), vu = !!complet(); if (b.hidden === vu) { b.hidden = !vu; placer(); } majVues(); if (!vu) { quitter3D(); return; }
  if (curseur !== null && curseur > plan.longueur) curseur = null;
  const v = plan.volumes, eq = Math.abs(v.solde) <= Math.max(0.5, 0.01 * (v.deblai + v.remblai));
  $("#v-long").textContent = nb(plan.longueur) + " m"; $("#v-deblai").textContent = nb(v.deblai) + " m³"; $("#v-remblai").textContent = nb(v.remblai) + " m³";
  $("#l-solde").textContent = eq ? "Terres équilibrées" : v.solde > 0 ? "Excédent" : "Manque"; $("#v-solde").textContent = eq ? "" : nb(Math.abs(v.solde)) + " m³";
  const A = plan.alertes, n = $("#b-alertes"); n.hidden = !A.length; if (!A.length) ouvrirAlertes(false);
  n.firstElementChild.textContent = `${A.length} point${A.length > 1 ? "s" : ""} à revoir`;
  if (!$("#alertes").hidden) remplirAlertes();
  // Murs, par ouvrage.
  const M = new Map(); for (const m of plan.murs) { const q = M.get(m.nom) || { surface: 0, longueur: 0, hauteur: 0 }; M.set(m.nom, { surface: q.surface + m.surface, longueur: q.longueur + m.s1 - m.s0, hauteur: Math.max(q.hauteur, m.hauteur) }); }
  for (const e of document.querySelectorAll(".mur")) e.remove();
  for (const [nom, m] of M) $("#bilan").append(creer("div", { className: "mur", title: `${nb(m.longueur)} m de long, ${nb(m.hauteur, 1)} m de haut au plus` }, creer("dt", { textContent: nom }), creer("dd", { textContent: nb(m.surface) + " m²" })));
  if (vueProfil === "tableau") remplirTableau(); else { dessinerLong(); dessinerTravers(); }
}
// Amène une abscisse au milieu de la carte ou de la vue 3D.
function montrerStation(s) { const c = surAxe(s), p = deLocal(c.p); if (EN3D) vue3.aller({ x: c.p[0], y: c.p[1], z: c.z }, 400); else { vue.x = p[0]; vue.y = p[1] - $("#profil").offsetHeight / 2 * parPixel(); vueChangee(); } }
function remplirAlertes() {
  $("#alertes").textContent = "";
  for (const a of plan.alertes) $("#alertes").append(creer("button", { type: "button", onclick: () => { allerProfil(a.s); montrerStation(a.s); } }, a.texte, creer("span", { textContent: nb(a.s) + " m" })));
}
function ouvrirAlertes(oui) { $("#alertes").hidden = !oui; $("#b-alertes").setAttribute("aria-expanded", String(oui)); if (oui) remplirAlertes(); }
$("#b-alertes").addEventListener("click", () => ouvrirAlertes($("#alertes").hidden));
$("#b-profil").addEventListener("click", () => { const c = $("#profil-corps"); c.hidden = !c.hidden; $("#b-profil").setAttribute("aria-expanded", String(!c.hidden)); placer(); majProfil(); });
function montrerProfil(v) { vueProfil = v; for (const b of $("#vue-profil").children) b.setAttribute("aria-pressed", String(b.dataset.v === v)); cLong.classList.toggle("vu", v === "long"); cTravers.parentNode.classList.toggle("vu", v === "travers"); $("#profil-corps").classList.toggle("en-tableau", v === "tableau"); majProfil(); }
$("#vue-profil").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) montrerProfil(b.dataset.v); });
function placer() { document.documentElement.style.setProperty("--bas", $("#profil").hidden ? "0px" : $("#profil").offsetHeight + 12 + "px"); }

// Le profil montré se voit aussi sur le plan ou en 3D.
function suivreCurseur() { if (EN3D) { vue3.marquer(); vue3.rendre(); } else redessiner(); }
// Sur le profil en long : promener le curseur, tirer un sommet pour imposer son altitude, toucher une pente pour la choisir.
let geste2 = null;
// Le curseur s'arrête sur les profils tabulés qu'il frôle.
const aimanterProfil = (x) => { const s = echelle.S(x), t = plan.tabulation.reduce((m, q) => (Math.abs(q.s - s) < Math.abs(m.s - s) ? q : m)); return Math.abs(echelle.X(t.s) - x) < 7 ? t.s : s; };
const ici = (e) => { const r = cLong.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
const noeudA = (p, k) => plan.reperes.find((n) => objetDe(n) && dist([echelle.X(n.s), echelle.Y(n.z)], p) < k);
cLong.addEventListener("pointerdown", (e) => { if (!echelle || trace) return; const p = ici(e), n = noeudA(p, e.pointerType === "mouse" ? 11 : 22); cLong.setPointerCapture(e.pointerId); geste2 = { p0: p, n: n || null, z: echelle.z, bouge: false }; if (!n) { curseur = aimanterProfil(p[0]); majProfil(); suivreCurseur(); } });
cLong.addEventListener("pointermove", (e) => {
  if (!echelle) return; const p = ici(e);
  if (geste2 && geste2.n !== null) { if (!geste2.bouge && dist(p, geste2.p0) < 4) return; geste2.bouge = true; objetDe(geste2.n).z = Math.round(echelle.Z(p[1]) * 100) / 100; recalculer(); return; }
  if (geste2 || e.pointerType === "mouse") { if (geste2 && dist(p, geste2.p0) > 6) geste2.bouge = true; curseur = aimanterProfil(p[0]); cLong.style.cursor = noeudA(p, 11) ? "ns-resize" : "default"; dessinerLong(); dessinerTravers(); suivreCurseur(); }
});
const fin2 = (e) => {
  const g = geste2; geste2 = null; if (!g || !echelle) return;
  if (g.n !== null) { if (g.bouge) { calculer(); valider(); } else choisir(g.n.sommet !== null ? { type: "sommet", i: g.n.sommet } : { type: "passage", i: g.n.passage }); }
  else if (!g.bouge && ici(e)[1] < 24) { const q = penteA(echelle.S(g.p0[0])); choisir({ type: "pente", s0: q.s0, s1: q.s1, s: echelle.S(g.p0[0]) }); }
  majProfil();
};
cLong.addEventListener("pointerup", fin2); cLong.addEventListener("pointercancel", () => { geste2 = null; });
cLong.addEventListener("pointerleave", (e) => { if (!geste2 && e.pointerType === "mouse") { curseur = null; dessinerLong(); dessinerTravers(); suivreCurseur(); } });
