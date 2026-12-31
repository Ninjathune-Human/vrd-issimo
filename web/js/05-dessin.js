// Dessin de la carte : fond, courbes de niveau, terrassements, chaussée, axe et poignées.
const TEINTES = { deblai: "#E08A2E", remblai: "#2E9C7B", projet: "#D3372C", courbe: "#7A4313", courbePhoto: "#E0A872", droite: "#22C55E", arc: "#06C4F0", accent: "#0A6FE8", alerte: "#B45309" };
const police = (t, g = 600) => `${g} ${t}px ${getComputedStyle(document.body).fontFamily}`;
let etiquettes = []; // pentes affichées, pour les toucher
const ecranLocal = ([x, y]) => { const { o, l, m } = repere, u = x - l[0], v = y - l[1]; return versEcran([o[0] + m[0] * u + m[2] * v, o[1] + m[1] * u + m[3] * v]); };
function repereLocal() {
  const r = DPR / parPixel(), m = repere.m, o = ecranLocal([0, 0]);
  ctx.setTransform(m[0] * r, -m[1] * r, m[2] * r, -m[3] * r, DPR * o[0], DPR * o[1]);
  return 1 / (repere.k * parPixel());
}
const pixels = () => ctx.setTransform(DPR, 0, 0, DPR, 0, 0);
const chemin = (L, ferme) => { L.forEach((p, i) => (i ? ctx.lineTo(p[0], p[1]) : ctx.moveTo(p[0], p[1]))); if (ferme) ctx.closePath(); };
const emprise = () => [...plan.stations.map((s) => s.q[0]), ...plan.stations.map((s) => s.q[6]).reverse()];

function dessiner() {
  pixels(); ctx.fillStyle = "#DDE3E0"; ctx.fillRect(0, 0, W, H);
  if (FONDS[calques.fond]) dessinerTuiles(FONDS[calques.fond]); else { ctx.fillStyle = "#F4F5F2"; ctx.fillRect(0, 0, W, H); }
  if (calques.cadastre && vue.z >= 15) dessinerTuiles(CADASTRE);
  if (repere) {
    if (calques.courbes && courbes) dessinerCourbes();
    if (complet()) dessinerProjet();
    if (etat.sommets.length) dessinerAxe();
  }
  pixels();
}
function tracerCourbes() {
  if (!tracesCourbes) {
    tracesCourbes = [new Path2D(), new Path2D()];
    for (const c of courbes.courbes) { const t = tracesCourbes[+c.m]; c.p.forEach((p, i) => (i ? t.lineTo(p[0], p[1]) : t.moveTo(p[0], p[1]))); if (c.f) t.closePath(); }
  }
  return tracesCourbes;
}
function dessinerCourbes() {
  tracerCourbes();
  ctx.save(); const e = repereLocal();
  // Dans l'emprise, les courbes du projet remplacent celles du terrain.
  if (complet()) { ctx.beginPath(); ctx.rect(-1e5, -1e5, 2e5, 2e5); chemin(emprise(), true); ctx.clip("evenodd"); }
  const ecart = courbes.espacement * e; ctx.lineJoin = "round";
  for (const [i, visible, l] of [[0, ecart > 6, 0.8], [1, ecart * courbes.maitresse / courbes.equidistance > 5, 1.5]]) if (visible) {
    ctx.strokeStyle = calques.fond === "photo" ? TEINTES.courbePhoto : TEINTES.courbe; ctx.lineWidth = l / e; ctx.stroke(tracesCourbes[i]);
  }
  ctx.restore();
  if (ecart * courbes.maitresse / courbes.equidistance > 18) altitudes();
}
// Altitude des courbes maîtresses, couchée sur la courbe.
function altitudes() {
  const photo = calques.fond === "photo";
  const posees = []; ctx.font = police(10); ctx.textAlign = "center"; ctx.textBaseline = "middle"; ctx.lineJoin = "round";
  for (const c of courbes.courbes) {
    if (!c.m) continue;
    const P = c.p.map(ecranLocal); let reste = 60;
    for (let i = 1; i < P.length; i++) {
      const [a, b] = [P[i - 1], P[i]], l = Math.hypot(b[0] - a[0], b[1] - a[1]); reste -= l; if (reste > 0) continue; reste = 320;
      const x = (a[0] + b[0]) / 2, y = (a[1] + b[1]) / 2;
      if (x < 0 || x > W || y < 0 || y > H || posees.some((p) => Math.hypot(p[0] - x, p[1] - y) < 60)) continue;
      posees.push([x, y]); let g = Math.atan2(b[1] - a[1], b[0] - a[0]); if (Math.abs(g) > Math.PI / 2) g += Math.PI;
      ctx.save(); ctx.translate(x, y); ctx.rotate(g); ctx.lineWidth = 2; ctx.strokeStyle = photo ? "rgba(20, 24, 22, .75)" : "rgba(255, 255, 255, .85)"; ctx.strokeText(nb(c.z), 0, 0); ctx.fillStyle = photo ? TEINTES.courbePhoto : TEINTES.courbe; ctx.fillText(nb(c.z), 0, 0); ctx.restore();
    }
  }
}
function dessinerProjet() {
  const S = plan.stations; ctx.save(); const e = repereLocal();
  const bande = (i, j) => { ctx.beginPath(); chemin([...S.map((s) => s.q[i]), ...S.map((s) => s.q[j]).reverse()], true); ctx.fill(); };
  // Talus : une teinte par sens, avec les barbules depuis la crête.
  for (const [cote, pied, bord] of [[0, 0, 1], [1, 6, 5]]) {
    for (const deblai of [true, false]) {
      ctx.beginPath();
      for (let i = 1; i < S.length; i++) if (S[i].deblai[cote] === deblai && !S[i].mur[cote]) chemin([S[i - 1].q[bord], S[i].q[bord], S[i].q[pied], S[i - 1].q[pied]], true);
      ctx.fillStyle = ctx.strokeStyle = deblai ? TEINTES.deblai : TEINTES.remblai; ctx.globalAlpha = 0.85; ctx.fill(); ctx.globalAlpha = 1;
    }
    if (e > 1.2) {
      ctx.beginPath(); let prochain = 0, rang = 0; const pas = Math.max(2.5, 7 / e);
      for (const s of S) {
        if (s.s < prochain || s.mur[cote]) continue; prochain = s.s + pas; rang++;
        const [c, f] = s.deblai[cote] ? [s.q[pied], s.q[bord]] : [s.q[bord], s.q[pied]], t = rang % 2 ? 0.95 : 0.45;
        ctx.moveTo(c[0], c[1]); ctx.lineTo(c[0] + (f[0] - c[0]) * t, c[1] + (f[1] - c[1]) * t);
      }
      ctx.strokeStyle = "rgba(20, 24, 22, .6)"; ctx.lineWidth = 0.8 / e; ctx.stroke();
    }
  }
  // Une polyligne par talus, au pied du remblai ou en crête du déblai.
  for (const [cote, pied] of [[0, 0], [1, 6]]) for (let i = 0; i < S.length;) { const t = talusA(cote, i); ctx.beginPath(); chemin(S.slice(t.a, t.b + 1).map((s) => s.q[pied])); ctx.strokeStyle = "rgba(20, 24, 22, .85)"; ctx.lineWidth = 1.6 / e; ctx.stroke(); i = t.b + 1; }
  ctx.fillStyle = "#C9CDC6"; bande(1, 5);
  // Murs : un trait fort en bord de plate-forme.
  ctx.beginPath(); for (const [cote, bord] of [[0, 1], [1, 5]]) for (let i = 1; i < S.length; i++) if (S[i].mur[cote] && S[i - 1].mur[cote]) chemin([S[i - 1].q[bord], S[i].q[bord]]);
  ctx.strokeStyle = "#171C1A"; ctx.lineWidth = 4 / e; ctx.stroke();
  ctx.fillStyle = "#6F7678"; bande(2, 4);
  const serre = courbes.equidistance / Math.max(etat.reglages.talus_deblai, etat.reglages.talus_remblai) * e;
  if (calques.courbes) for (const [L, l, visible] of [[plan.fines, 0.9, courbes.espacement * e > 4], [plan.fines_talus, 0.9, serre > 6], [plan.maitresses, 1.6, true]]) {
    if (!visible) continue;
    ctx.beginPath(); for (let i = 0; i < L.length; i += 4) { ctx.moveTo(L[i], L[i + 1]); ctx.lineTo(L[i + 2], L[i + 3]); }
    ctx.strokeStyle = TEINTES.projet; ctx.lineWidth = l / e; ctx.stroke();
  }
  ctx.restore();
}
function dessinerAxe() {
  const P = etat.sommets.map((s) => versEcran([s.x, s.y])); if (trace && survol) P.push(versEcran([survol.x, survol.y]));
  ctx.lineCap = ctx.lineJoin = "round"; ctx.beginPath(); chemin(P);
  ctx.strokeStyle = "rgba(0, 0, 0, .45)"; ctx.lineWidth = 2.6; ctx.stroke(); ctx.strokeStyle = "#FFF"; ctx.lineWidth = 1.1; ctx.stroke();
  if (plan) {
// Axe : droites en vert, courbes en cyan.
    const A = plan.axe.map(ecranLocal), l = complet() ? 2.5 : 4; ctx.beginPath(); chemin(A); ctx.strokeStyle = "rgba(10, 16, 14, .7)"; ctx.lineWidth = l + 2; ctx.stroke();
    ctx.lineWidth = l; ctx.lineCap = "butt"; for (const t of plan.troncons) { ctx.beginPath(); chemin(A.slice(t.de, t.a + 1)); ctx.strokeStyle = t.courbe ? TEINTES.arc : TEINTES.droite; ctx.stroke(); } ctx.lineCap = "round";
  }
  const portee = complet() && choix && choix.type === "pente" ? [choix.s0, choix.s1] : null;
  const surligner = (L) => { ctx.beginPath(); chemin(L); ctx.lineCap = "butt"; ctx.strokeStyle = "#FFF"; ctx.lineWidth = 7; ctx.stroke(); ctx.strokeStyle = TEINTES.accent; ctx.lineWidth = 4; ctx.stroke(); ctx.lineCap = "round"; };
  // L'élément d'axe choisi se surligne d'un bout à l'autre, le talus choisi le long de son pied ou de sa crête.
  const element = plan && choix && (choix.type === "element" ? elementA(choix.s) : choix.type === "sommet" && plan.raccords[choix.i] && plan.raccords[choix.i].r ? elementA(plan.raccords[choix.i].s) : null);
  if (element) surligner(plan.axe.slice(element.de, element.a + 1).map(ecranLocal));
  if (complet() && choix && choix.type === "talus") { const t = talusDe(choix); surligner(plan.stations.slice(t.a, t.b + 1).map((s) => ecranLocal(s.q[t.cote ? 6 : 0]))); }
  if (portee) {
    const [a, b] = portee, L = [surAxe(a).p, ...plan.stations.filter((s) => s.s > a && s.s < b).map((s) => s.q[3]), surAxe(b).p];
    ctx.beginPath(); chemin(L.map(ecranLocal)); ctx.strokeStyle = TEINTES.accent; ctx.lineWidth = 4; ctx.stroke();
  }
  etiquettes = []; occupes = [];
  if (complet()) {
    // Une étiquette par pente ; trop serrées, une seule par alignement, avec sa pente moyenne.
    const e = 1 / (repere.k * parPixel());
    if (calques.profils) dessinerTabulation();
    for (let i = 0, S = plan.pentes; i < S.length;) {
      const c = S.filter((p) => porteur(p) === porteur(S[i])), a = c[0], b = c.at(-1); i += c.length;
      if (c.every((p) => (p.s1 - p.s0) * e > 84)) c.forEach(etiquetterPente);
      else if ((b.s1 - a.s0) * e > 64) etiquetterPente({ ...a, s1: b.s1, p: c.reduce((s, p) => s + p.p * (p.s1 - p.s0), 0) / (b.s1 - a.s0), forte: c.some((p) => p.forte) });
    }
    if (curseur !== null) {
      const c = surAxe(curseur), n = [Math.sin(c.d), -Math.cos(c.d)], t = plan.stations.reduce((m, s) => (Math.abs(s.s - curseur) < Math.abs(m.s - curseur) ? s : m));
      ctx.beginPath(); chemin([t.q[0], t.q[6]].map(ecranLocal)); ctx.strokeStyle = "#FFF"; ctx.lineWidth = 5; ctx.stroke(); ctx.strokeStyle = TEINTES.accent; ctx.lineWidth = 2.5; ctx.stroke();
    }
  }
  P.forEach((s, i) => {
    const r = plan && plan.raccords[i], pris = choix && choix.type === "sommet" && choix.i === i;
    if (r && !trace && poigneeVisible(i)) {
      const a = poigneeRayon(i); ctx.beginPath(); ctx.rect(a[0] - 4.5, a[1] - 4.5, 9, 9); ctx.fillStyle = "#FFF"; ctx.fill(); ctx.strokeStyle = "#171C1A"; ctx.lineWidth = 2; ctx.stroke();
      ecrire(`R ${nb(r.r, r.r < 20 ? 1 : 0)}`, placeRayon(s, a), "#171C1A");
    }
    ctx.beginPath(); ctx.arc(s[0], s[1], 7, 0, 2 * Math.PI); ctx.fillStyle = pris ? TEINTES.accent : "#FFF"; ctx.fill(); ctx.strokeStyle = pris ? "#FFF" : "#171C1A"; ctx.lineWidth = 2; ctx.stroke();
  });
}
function ecrire(t, [x, y], couleur, taille = 12) {
  ctx.font = police(taille); ctx.textAlign = "center"; ctx.textBaseline = "middle"; ctx.lineJoin = "round"; ctx.lineWidth = 1.8; ctx.strokeStyle = "#FFF"; ctx.strokeText(t, x, y); ctx.fillStyle = couleur; ctx.fillText(t, x, y);
}
// Poignée du rayon : au centre d'un lacet, au milieu d'un arc, ou un peu plus loin sur la bissectrice quand l'arc touche presque le sommet.
function bissectrice(i) {
  const [a, s, b] = [-1, 0, 1].map((d) => versEcran([etat.sommets[i + d].x, etat.sommets[i + d].y])), u = [a, b].map((p) => { const l = dist(p, s) || 1; return [(p[0] - s[0]) / l, (p[1] - s[1]) / l]; });
  const m = [u[0][0] + u[1][0], u[0][1] + u[1][1]], l = Math.hypot(...m) || 1, phi = Math.PI - Math.acos(Math.max(-1, Math.min(1, u[0][0] * u[1][0] + u[0][1] * u[1][1])));
  const e = 1 / (parPixel() * repere.k), f = (1 / Math.cos(phi / 2) - 1) * e, r = plan.raccords[i]; // pixels par mètre de rayon
  if (r.centre) { // lacet : du fond de la boucle à son centre
    const c = ecranLocal(r.centre), q = complet() ? ecranLocal(surAxe(r.s).p) : s, d = dist(c, q) || 1;
    return { s: q, m: [(c[0] - q[0]) / d, (c[1] - q[1]) / d], f: e, d: Math.max(26, r.r * e), visible: r.r * e > 12 };
  }
  return { s, m: [m[0] / l, m[1] / l], f, d: Math.max(26, plan.raccords[i].r * f), visible: Math.min(dist(a, s), dist(b, s)) > 60 };
}
const poigneeVisible = (i) => i > 0 && i < etat.sommets.length - 1 && plan.raccords[i].r > 0 && plan.raccords[i].meneur === i && bissectrice(i).visible;
function poigneeRayon(i) { const { s, m, d } = bissectrice(i); return [s[0] + m[0] * d, s[1] + m[1] * d]; }
const placeRayon = (s, a) => { const l = dist(s, a) || 1; return [s[0] + (s[0] - a[0]) / l * 22, s[1] + (s[1] - a[1]) / l * 20]; };
// Profils tabulés : un trait en travers, la cote de chaque bord de chaussée dans son prolongement, et leur numéro dans un cercle, à gauche de préférence.
// Le trait est toujours là. Une cote gênée glisse dans son prolongement ; sans place libre, elle seule attend que l'on zoome. Un losange aux points de passage.
const losange = (g, [x, y], r) => { g.beginPath(); g.moveTo(x, y - r); g.lineTo(x + r, y); g.lineTo(x, y + r); g.lineTo(x - r, y); g.closePath(); };
const stationA = (s) => plan.stations.find((q) => q.s >= s - 1e-6) || plan.stations.at(-1);
const RAYON_N = 10; // cercle du numéro de profil
let occupes = []; // points de l'écran pris par les sommets, les poignées et les cotes, avec une marge en troisième pour les numéros
function dessinerTabulation() {
  // Les points de passage prennent leur place d'abord, puis les points caractéristiques.
  const poses = [], pris = occupes = etat.sommets.flatMap((q, i) => { const s = versEcran([q.x, q.y]); if (trace || !poigneeVisible(i)) return [s]; const a = poigneeRayon(i), [x, y] = placeRayon(s, a); return [s, a, [x - 8, y], [x + 8, y]]; }).concat(plan.passages.map((s) => ecranLocal(surAxe(s).p))); ctx.lineCap = "butt"; ctx.font = police(11); const long = ctx.measureText("0000,00").width;
  const peignes = [...plan.tabulation].sort((a, b) => rangTabule(a) - rangTabule(b)).flatMap((t) => {
    const s = stationA(t.s), [a, b] = [s.q[1], s.q[5]].map(ecranLocal), l = dist(a, b) || 1, m = ecranLocal(s.q[3]);
    return m[0] < -50 || m[0] > W + 50 || m[1] < -50 || m[1] > H + 50 ? [] : [{ t, s, a, b, m, u: [(a[0] - b[0]) / l, (a[1] - b[1]) / l] }];
  });
  const traits = [];
  ctx.beginPath(); for (const { a, b, m, u } of peignes) if (traits.every((q) => dist(m, q) > 5)) { traits.push(m); ctx.moveTo(a[0] + u[0] * 6, a[1] + u[1] * 6); ctx.lineTo(b[0] - u[0] * 6, b[1] - u[1] * 6); }
  ctx.strokeStyle = "rgba(255, 255, 255, .9)"; ctx.lineWidth = 3; ctx.stroke(); ctx.strokeStyle = "#171C1A"; ctx.lineWidth = 1.2; ctx.stroke();
  for (const { t, s, a, b, m, u } of peignes) {
    if (poses.some((q) => dist(m, q) < 22)) continue;
    // Centre de la cote et points qu'elle occupe, avec ou sans le numéro.
    const libre = (i, numero) => {
      const [x, y] = i ? b : a, sens = i ? -1 : 1, en = (d) => [x + sens * u[0] * d, y + sens * u[1] * d];
      for (const recul of [0, 14, 28, 42, 56, 70, 84]) { const c = 10 + recul + long / 2, n = numero && [...en(c + long / 2 + 5 + RAYON_N), 5], L = [-15, 0, 15].map((d) => en(c + d)); if (n) L.push(n); if (L.every((q) => pris.every((o) => dist(o, q) > 13 + (o[2] || 0) + (q[2] || 0)))) return { c: en(c), n, L }; }
      return null;
    };
    const gauche = libre(0, true), droite = (!gauche && libre(1, true)) || libre(1, false), place = [gauche || libre(0, false), droite];
    if (!place[0] && !place[1]) continue;
    poses.push(m);
    // Écrites le long du trait, jamais à l'envers.
    let angle = Math.atan2(u[1], u[0]); if (Math.cos(angle) < -1e-6) angle += Math.PI;
    place.forEach((p, i) => {
      if (!p) return;
      pris.push(...p.L); ctx.save(); ctx.translate(...p.c); ctx.rotate(angle); ecrire(nb(s.q[i ? 4 : 2][2], 2), [0, 0], "#171C1A", 11); ctx.restore();
      if (!p.n) return;
      const teinte = t.passage !== null ? TEINTES.accent : "#171C1A"; ctx.beginPath(); ctx.arc(p.n[0], p.n[1], RAYON_N, 0, 2 * Math.PI); ctx.fillStyle = "#FFF"; ctx.fill(); ctx.strokeStyle = teinte; ctx.lineWidth = 1.2; ctx.stroke();
      ctx.font = police(t.n > 99 ? 9.5 : 11); ctx.fillStyle = teinte; ctx.fillText(t.n, p.n[0], p.n[1] + 0.5);
    });
  }
  etat.passages.forEach((p, i) => {
    const m = ecranLocal(surAxe(plan.passages[i]).p), pris = choix && choix.type === "passage" && choix.i === i;
    losange(ctx, m, 8); ctx.fillStyle = pris || p.z !== undefined ? TEINTES.accent : "#FFF"; ctx.fill(); ctx.strokeStyle = pris ? "#FFF" : "#171C1A"; ctx.lineWidth = 2; ctx.stroke();
  });
}
// Cadenas fermé, dans une boîte de 12.
function cadenas(g, x, y, couleur) { g.beginPath(); g.roundRect(x + 1.5, y + 5, 9, 6.5, 1.5); g.fillStyle = couleur; g.fill(); g.beginPath(); g.arc(x + 6, y + 5, 2.8, Math.PI, 0); g.strokeStyle = couleur; g.lineWidth = 1.5; g.stroke(); }
// Pente posée sur l'axe, avec une flèche vers l'aval. Bleue, avec un cadenas, si elle est bloquée.
function etiquetterPente(p) {
  const t = nb(Math.abs(100 * p.p), 1) + " %"; ctx.font = police(12); const l = ctx.measureText(t).width + (p.impose ? 50 : 34);
  // Au plus près du milieu, là où elle ne couvre ni cote ni poignée.
  const lieu = (f) => { const s = p.s0 + f * (p.s1 - p.s0), q = surAxe(s); return { ...q, s, e: ecranLocal(q.p) }; }, libre = ({ e }) => occupes.every((o) => Math.abs(o[0] - e[0]) > l / 2 + 8 || Math.abs(o[1] - e[1]) > 20);
  const L = [0.5, 0.44, 0.56, 0.38, 0.62, 0.32, 0.68, 0.26, 0.74, 0.2, 0.8].map(lieu), c = L.find(libre) || (p.impose || p.forte || (choix && choix.type === "pente" && L[0].s >= choix.s0 && L[0].s <= choix.s1) ? L[0] : null); if (!c) return; const [x, y] = c.e, pris = choix && choix.type === "pente" && c.s >= choix.s0 && c.s <= choix.s1, plein = p.impose || pris;
  ctx.beginPath(); ctx.roundRect(x - l / 2, y - 12, l, 24, 7); ctx.fillStyle = p.forte ? TEINTES.alerte : plein ? TEINTES.accent : "#FFF"; ctx.fill(); ctx.strokeStyle = "rgba(17, 22, 20, .35)"; ctx.lineWidth = 1; ctx.stroke();
  const encre = p.forte || plein ? "#FFF" : "#171C1A"; ctx.save(); ctx.translate(x - l / 2 + 15, y); ctx.rotate(-c.d + (p.p > 0 ? Math.PI : 0));
  ctx.beginPath(); ctx.moveTo(-6, 0); ctx.lineTo(6, 0); ctx.moveTo(2, -4); ctx.lineTo(6, 0); ctx.lineTo(2, 4); ctx.strokeStyle = encre; ctx.lineWidth = 1.6; ctx.stroke(); ctx.restore();
  ctx.textAlign = "left"; ctx.textBaseline = "middle"; ctx.fillStyle = encre; ctx.fillText(t, x - l / 2 + 26, y + 0.5);
  if (p.impose) cadenas(ctx, x + l / 2 - 19, y - 7, encre);
  etiquettes.push({ x, y, l, s0: p.s0, s1: p.s1 });
}
