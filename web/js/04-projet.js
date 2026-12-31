// Projet : sommets de l'axe en Mercator, réglages, calcul, historique, enregistrement dans le navigateur.
const VOIES = {
  montagne: { nom: "Relief difficile", chaussee: 5.5, accotement: 1, vitesse: 40, vitesses: [30, 40, 50, 60] },
  chemin: { nom: "Chemin étroit", chaussee: 4, accotement: 0.5, vitesse: 20, vitesses: [20, 30] },
  desserte: { nom: "Desserte", chaussee: 6, accotement: 1, vitesse: 30, vitesses: [20, 30, 40, 50] },
  r2: { nom: "Route R2", chaussee: 6.5, accotement: 2.75, vitesse: 70, vitesses: [70, 80, 90] },
  r1: { nom: "Route R1", chaussee: 7, accotement: 2.75, vitesse: 90, vitesses: [90] },
};
// Relief difficile, routes neuves : chaussée et bande dérasée selon les fonctions (ARP 2022, tableau 14).
const FONCTIONS = [["elevees", "Élevées", 6.5, 1.75], ["moyennes", "Intermédiaires", 6, 1.5], ["moderees", "Modérées", 5.5, 1.5], ["faibles", "Faible trafic", 5.5, 1]];
const REGLAGES = { voie: "montagne", chaussee: 5.5, accotement: 1, vitesse: 40, neige: false, lacets: "partage", devers: 0.025, talus_deblai: 1, talus_remblai: 2 / 3, couches: [{ nom: "BBSG 0/10", e: 0.06, large: false }, { nom: "GNT 0/31,5", e: 0.34, large: true }], decapage: 0.2, reemploi: 1, extremites: true };
const MATERIAUX = ["BBSG 0/10", "BBSG 0/14", "BBME 0/10", "BBM 0/10", "BBTM 0/6", "GB3 0/14", "GB4 0/14", "EME2 0/14", "GNT 0/20", "GNT 0/31,5", "GC3 0/20", "Béton"];
const epaisseur = () => etat.reglages.couches.reduce((e, c) => e + c.e, 0);
// Teinte d'une couche selon sa famille : enrobé, base bitumineuse, béton, ou grave.
const teinteCouche = (nom) => (/^(BB|EB)/i.test(nom) ? "#3A4140" : /^(GB|EME)/i.test(nom) ? "#6C7371" : /^B[ée]ton/i.test(nom) ? "#A9B0AE" : nom === "Accotements" ? "#CDB98F" : "#A98F63");
const TABULATION = { plan: true, milieux: false, long: true, extremes: true, pas: 20, mini: 5, premier: 1 };
// Points de passage et talus réglés tiennent à des points du plan : ils restent en place quand l'axe bouge.
const etat = { sommets: [], passages: [], sections: [], tabulation: { ...TABULATION }, reglages: { ...REGLAGES } };
let plan = null, survol = null, trace = false, choix = null, curseur = null; // choix : { type: "sommet" | "passage" | "couche", i }, { type: "pente", s0, s1, s }, { type: "element", s } ou { type: "talus", cote, s }
let EN3D = false, vue3 = null;
const calques = { fond: "photo", cadastre: true, courbes: true, profils: true };

function calculer() {
  calculerPlan();
  majProfil(); redessiner(); if (EN3D) vue3.suivre();
}
function calculerPlan() {
  resoudre();
  if (complet() && suivreTalus()) { resoudre(); suivreTalus(); }
}
function resoudre() {
  const S = trace && survol ? [...etat.sommets, survol] : etat.sommets;
  plan = null;
  if (S.length > 1 && !repere) repere = creerRepere([S[0].x, S[0].y]);
  if (Moteur.ex && S.length > 1) {
    const local = (s) => { const [x, y] = versLocal([s.x, s.y]); return { ...s, x, y }; };
    plan = Moteur.appeler("projet_json", { sommets: S.map(local), passages: etat.passages.map(local), sections: etat.sections.map((s) => ({ ...s, de: versLocal(s.de), a: versLocal(s.a) })), tabulation: etat.tabulation, reglages: etat.reglages, equidistance: courbes ? courbes.equidistance : 0, maitresse: courbes ? courbes.maitresse : 0 });
  }
}
// Un geste recalcule une fois par image au plus.
let calcul = 0;
function recalculer() { if (!calcul) calcul = requestAnimationFrame(() => { calcul = 0; calculer(); }); }

const histoire = { avant: [], apres: [] };
function valider() {
  const s = JSON.stringify(etat);
  if (histoire.avant.at(-1) !== s) { histoire.avant.push(s); if (histoire.avant.length > 100) histoire.avant.shift(); histoire.apres = []; }
  enregistrer(); majOutils(); majReglages(); suivreRelief(); inviter();
}
function enregistrer() { try { localStorage.setItem("vrd-issimo", JSON.stringify({ etat, vue, calques })); } catch (e) { /* stockage indisponible */ } }
function reprendre(s) { Object.assign(etat, JSON.parse(s)); choix = null; calculer(); enregistrer(); majOutils(); majReglages(); suivreRelief(); inviter(); }
function annuler() { if (histoire.avant.length > 1) { histoire.apres.push(histoire.avant.pop()); reprendre(histoire.avant.at(-1)); } }
function retablir() { const s = histoire.apres.pop(); if (s) { histoire.avant.push(s); reprendre(s); } }

function choisir(c) { choix = c; if (c) ouvrirReglages(true); majReglages(); redessiner(); if (vueProfil !== "tableau") dessinerTravers(); }
function tracer(oui) { trace = oui; survol = null; if (oui) choix = null; calculer(); majOutils(); majReglages(); inviter(); }
function supprimerSommet(i) {
  etat.sommets.splice(i, 1);
  if (etat.sommets.length < 2) viderAxe();
  choix = null; calculer(); valider();
}
// Nouveau sommet sur l'axe. Deux droites ne se suivent jamais : posé sur une droite, il s'en écarte assez pour porter un arc,
// et tourne dans le sens du virage voisin pour ne pas créer de contre-courbe.
function ajouterSommet(s) {
  const S = etat.sommets, i = coteA(s) + 1, [x, y] = enPlan(s), { p } = S[i - 1];
  S.splice(i, 0, { x, y, ...(p === undefined ? {} : { p }) }); calculerPlan();
  if (!plan.raccords[i].r) {
    const a = S[i - 1], b = S[i + 1], l = Math.hypot(b.x - a.x, b.y - a.y), la = Math.hypot(x - a.x, y - a.y), ecart = 0.08 * la * (l - la) / l;
    const virage = (u, v, w) => (u && v && w ? (v.x - u.x) * (w.y - v.y) - (v.y - u.y) * (w.x - v.x) : 0), sens = (virage(S[i - 2], a, b) || virage(a, b, S[i + 2])) < 0 ? -1 : 1;
    Object.assign(S[i], { x: x + sens * ecart * (b.y - a.y) / l, y: y - sens * ecart * (b.x - a.x) / l });
  }
  choix = { type: "sommet", i }; calculer(); valider();
}
// Position sur l'axe à une abscisse, dans le repère local, avec la direction.
function surAxe(s) {
  const S = plan.stations; let a = 0, b = S.length - 1;
  while (b - a > 1) { const m = (a + b) >> 1; if (S[m].s <= s) a = m; else b = m; }
  const p = S[a], q = S[b], t = Math.max(0, Math.min(1, (s - p.s) / (q.s - p.s || 1))), l = (u, v) => u + (v - u) * t;
  return { p: [l(p.q[3][0], q.q[3][0]), l(p.q[3][1], q.q[3][1])], d: Math.atan2(q.q[3][1] - p.q[3][1], q.q[3][0] - p.q[3][0]), z: l(p.z, q.z), tn: l(p.tn, q.tn) };
}
// ---- Talus. D'un côté, un talus est la suite des profils tous en déblai, ou tous en remblai : c'est ce qui fixe sa longueur.
const NATURES = ["deblai", "remblai"], coteTalus = (t) => (t.gauche ? 0 : 1), natureTalus = (t) => (t.deblai ? 0 : 1);
const talusDe = (c) => talusA(c.cote, plan.stations.indexOf(stationA(c.s)));
function talusA(cote, n) {
  const S = plan.stations, d = S[n].deblai[cote]; let a = n, b = n; while (a > 0 && S[a - 1].deblai[cote] === d) a--; while (b < S.length - 1 && S[b + 1].deblai[cote] === d) b++;
  return { cote, a, b, s0: S[a].s, s1: S[b].s, nature: d ? 0 : 1 };
}
const reglesDe = (t) => etat.sections.filter((r, i) => coteTalus(r) === t.cote && natureTalus(r) === t.nature && plan.sections[i][0] <= t.s1 && plan.sections[i][1] >= t.s0);
// Portée d'un réglage : le talus et la moitié de ses voisins, où il est sans effet. Le talus peut ainsi s'allonger un peu sans la quitter.
function porteeTalus(t) {
  const S = plan.stations, milieu = (n) => { const v = talusA(t.cote, n); return (v.s0 + v.s1) / 2; };
  return { de: enPlan(t.a ? milieu(t.a - 1) : 0), a: enPlan(t.b < S.length - 1 ? milieu(t.b + 1) : plan.longueur), en: enPlan((t.s0 + t.s1) / 2) };
}
function reglerTalus(t, valeur) {
  const R = reglesDe(t), e = porteeTalus(t); etat.sections = etat.sections.filter((r) => !R.includes(r));
  if (valeur) etat.sections.push({ gauche: t.cote === 0, droite: t.cote === 1, [NATURES[t.nature]]: valeur, ...e });
}
// Après un calcul, chaque réglage suit son talus. Rend vrai s'il faut recalculer.
function suivreTalus() {
  let change = false;
  etat.sections.forEach((r, i) => {
    if (!r.en) return;
    const [s0, s1] = plan.sections[i], c = coteTalus(r), oui = natureTalus(r) === 0, p = versLocal(r.en), S = plan.stations; let n = -1, d = Infinity;
    S.forEach((q, j) => { if (q.deblai[c] === oui && q.s >= s0 && q.s <= s1) { const e = Math.hypot(q.q[3][0] - p[0], q.q[3][1] - p[1]); if (e < d) { d = e; n = j; } } });
    if (n < 0) return; // plus de talus de ce sens ici : le réglage attend
    const t = talusA(c, n);
    if (t.s0 < s0 - 0.2 || t.s1 > s1 + 0.2 || S.some((q, j) => (j < t.a || j > t.b) && q.deblai[c] === oui && q.s > s0 + 0.2 && q.s < s1 - 0.2)) { Object.assign(r, porteeTalus(t)); change = true; }
  });
  return change;
}
// ---- Élément de l'axe en plan : une droite, ou une courbe avec ses clothoïdes, d'un seul tenant.
function elementA(s) {
  const T = plan.troncons, i = Math.max(0, T.findIndex((t) => s <= t.s1 + 1e-6)), pareil = (t) => t && t.courbe && T[i].courbe && t.sens === T[i].sens; let a = i, b = i; while (pareil(T[a - 1])) a--; while (pareil(T[b + 1])) b++;
  const e = { courbe: T[i].courbe, de: T[a].de, a: T[b].a, s0: T[a].s0, s1: T[b].s1 };
  if (e.courbe) e.sommet = plan.raccords.reduce((m, r, j) => (r.r && Math.abs(r.s - (e.s0 + e.s1) / 2) < Math.abs(plan.raccords[m].s - (e.s0 + e.s1) / 2) ? j : m), plan.raccords.findIndex((r) => r.r)), e.sommet = plan.raccords[e.sommet].meneur;
  return e;
}
function viderAxe() { etat.sommets = []; etat.passages = []; etat.sections = []; }
const enPlan = (s) => deLocal(surAxe(s).p);

// ---- Pentes : une section va d'un point tenu (sommet ou point de passage) au suivant, et le premier porte sa pente.
const porteur = (q) => (q.sommet !== null ? etat.sommets[q.sommet] : etat.passages[q.passage]);
const pentesDe = (s0, s1) => plan.pentes.filter((q) => (q.s0 + q.s1) / 2 > s0 && (q.s0 + q.s1) / 2 < s1);
const penteA = (s) => plan.pentes.find((q) => s <= q.s1) || plan.pentes.at(-1);
// Point tenu à cette abscisse : celui qui y est, sinon un point de passage créé pour l'occasion.
function tenir(s) {
  const n = plan.noeuds.find((q) => Math.abs(q.s - s) < 1 && (q.sommet !== null || q.passage !== null)), q = n && plan.pentes.find((p) => Math.abs(p.s0 - n.s) < 1e-6);
  if (n) return q ? porteur(q) : null;
  const i = plan.passages.findIndex((q) => Math.abs(q - s) < 1); if (i >= 0) return etat.passages[i];
  const [x, y] = enPlan(s), p = { x, y, auto: true }; etat.passages.push(p); plan.passages.push(s); return p;
}
// La même pente de `s0` à `s1`, y compris au départ des points tenus entre les deux.
function imposer(s0, s1, v) {
  for (const n of plan.reperes) if (n.s > s0 + 1 && n.s < s1 - 1) (n.passage !== null ? etat.passages[n.passage] : etat.sommets[n.dernier]).p = v;
  tenir(s1); tenir(s0).p = v;
}
function bloquer(s0, s1) { for (const q of pentesDe(s0, s1)) if (!q.impose) imposer(q.s0, q.s1, q.p); }
function liberer(s0, s1) {
  for (const q of pentesDe(s0, s1)) if (q.impose) delete porteur(q).p;
  // Un point de passage créé pour tenir une pente disparaît avec elle.
  etat.passages = etat.passages.filter((p, i) => { const avant = plan.pentes.findLast((q) => q.s1 <= plan.passages[i] + 1); return !p.auto || p.p !== undefined || p.rv !== undefined || p.z !== undefined || (avant && porteur(avant).p !== undefined); });
}
function ajouterPassage(s) { const [x, y] = enPlan(s); etat.passages.push({ x, y }); calculer(); valider(); choisir({ type: "passage", i: etat.passages.length - 1 }); }
function supprimerPassage(i) { etat.passages.splice(i, 1); choix = null; calculer(); valider(); }
// Profil tabulé à une abscisse, et son nom.
const tabuleA = (s, d = 0.3) => plan.tabulation.find((q) => Math.abs(q.s - s) < d);
const nomProfil = (q) => "P" + q.n;
const reperer = (s) => { const q = tabuleA(s); return q ? nomProfil(q) : nb(s) + " m"; };
const complet = () => plan && plan.relief;
const nb = (v, d = 0) => v.toLocaleString("fr-FR", { minimumFractionDigits: d, maximumFractionDigits: d, signDisplay: "negative" });
