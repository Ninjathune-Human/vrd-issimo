// Projet : sommets de l'axe en Mercator, réglages, calcul, historique, enregistrement dans le navigateur.
const VOIES = {
  montagne: { nom: "Relief difficile", chaussee: 5.5, accotement: 1 },
  desserte: { nom: "Desserte", chaussee: 6, accotement: 1 },
  r2: { nom: "Route R2", chaussee: 6.5, accotement: 2.75 },
  r1: { nom: "Route R1", chaussee: 7, accotement: 2.75 },
};
// Relief difficile, routes neuves : chaussée et bande dérasée selon les fonctions (ARP 2022, tableau 14).
const FONCTIONS = [["elevees", "Élevées", 6.5, 1.75], ["moyennes", "Intermédiaires", 6, 1.5], ["moderees", "Modérées", 5.5, 1.5], ["faibles", "Faible trafic", 5.5, 1]];
const REGLAGES = { voie: "montagne", chaussee: 5.5, accotement: 1, vitesse: 40, neige: false, lacets: "partage", devers: 0.025, talus_deblai: 1, talus_remblai: 2 / 3, structure: 0.4, decapage: 0.2, reemploi: 1, extremites: true };
const etat = { sommets: [], reglages: { ...REGLAGES } };
let plan = null, survol = null, trace = false, choix = null, curseur = null; // choix : { type: "sommet" | "cote", i }
let EN3D = false, vue3 = null;
const calques = { fond: "photo", cadastre: true, courbes: true };

function calculer() {
  if (geste && geste.vers) { const v = geste.vers; geste.vers = null; deplacer(v); } else calculerPlan();
  majProfil(); redessiner(); if (EN3D) vue3.suivre();
}
function calculerPlan() {
  const S = trace && survol ? [...etat.sommets, survol] : etat.sommets;
  plan = null;
  if (S.length > 1 && !repere) repere = { o: [S[0].x, S[0].y], k: cosLat(S[0].y) };
  if (Moteur.ex && S.length > 1) {
    const sommets = S.map((s) => { const [x, y] = versLocal([s.x, s.y]); return { ...s, x, y }; });
    plan = Moteur.appeler("projet_json", { sommets, reglages: etat.reglages, equidistance: courbes ? courbes.equidistance : 0, maitresse: courbes ? courbes.maitresse : 0 });
  }
}
// Un geste recalcule une fois par image au plus.
let calcul = 0;
function recalculer() { if (!calcul) calcul = requestAnimationFrame(() => { calcul = 0; calculer(); }); }
const tropCourt = () => !!plan && plan.raccords.some((r) => r.court);
// Un sommet tiré s'arrête là où un rayon passerait sous le minimum.
function deplacer({ s, x, y }) {
  const a = { x: s.x, y: s.y }, libre = tropCourt(), aller = (t) => { s.x = a.x + (x - a.x) * t; s.y = a.y + (y - a.y) * t; calculerPlan(); return libre || !tropCourt(); };
  if (aller(1)) return;
  let bas = 0, haut = 1; for (let i = 0; i < 4; i++) { const t = (bas + haut) / 2; if (aller(t)) bas = t; else haut = t; }
  aller(bas);
}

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

function choisir(c) { choix = c; if (c) ouvrirReglages(true); majReglages(); redessiner(); }
function tracer(oui) { trace = oui; survol = null; if (oui) choix = null; calculer(); majOutils(); majReglages(); inviter(); }
function supprimerSommet(i) {
  etat.sommets.splice(i, 1);
  if (etat.sommets.length < 2) etat.sommets = [];
  choix = null; calculer(); valider();
}
// Position sur l'axe à une abscisse, dans le repère local, avec la direction.
function surAxe(s) {
  const S = plan.stations; let a = 0, b = S.length - 1;
  while (b - a > 1) { const m = (a + b) >> 1; if (S[m].s <= s) a = m; else b = m; }
  const p = S[a], q = S[b], t = Math.max(0, Math.min(1, (s - p.s) / (q.s - p.s || 1))), l = (u, v) => u + (v - u) * t;
  return { p: [l(p.q[3][0], q.q[3][0]), l(p.q[3][1], q.q[3][1])], d: Math.atan2(q.q[3][1] - p.q[3][1], q.q[3][0] - p.q[3][0]), z: l(p.z, q.z), tn: l(p.tn, q.tn) };
}
const complet = () => plan && plan.relief;
const nb = (v, d = 0) => v.toLocaleString("fr-FR", { minimumFractionDigits: d, maximumFractionDigits: d });
