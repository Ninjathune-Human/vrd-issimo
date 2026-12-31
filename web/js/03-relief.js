// Relief : une grille d'altitudes de l'IGN couvre l'axe et la vue, relue quand on en sort.
const MODELES = [
  ["IGNF_LIDAR-HD_MNT_ELEVATION.ELEVATIONGRIDCOVERAGE.WGS84G", 17],
  ["ELEVATION.ELEVATIONGRIDCOVERAGE.HIGHRES", 15],
];
const Z_RELIEF = 15.5, MARGE = 130; // zoom où le relief de la vue est lu ; terrain lu autour de l'axe (m)
let zone = null;      // { x0, y0, x1, y1 } en Mercator
let repere = null;    // repère local du calcul : voir creerRepere
let releve = null;    // grille d'altitudes : { o, pas, nx, z }, du sud au nord
let courbes = null, tracesCourbes = null, etatRelief = "", lecture = 0, attente = 0;
// Lambert-93 (IGN, RGF93) : le projet se calcule dans ces coordonnées, à une origine près, et s'exporte donc sans conversion.
const L93 = { n: 0.725607765053267, c: 11754255.4261, x: 700000, y: 12655612.0499, e: 0.0818191910428158 };
function versLambert(lon, lat) {
  const s = Math.sin(lat * Math.PI / 180), q = Math.atanh(s) - L93.e * Math.atanh(L93.e * s), r = L93.c * Math.exp(-L93.n * q), g = L93.n * (lon - 3) * Math.PI / 180;
  return [L93.x + r * Math.sin(g), L93.y - r * Math.cos(g)];
}
function deLambert(x, y) {
  const dx = x - L93.x, dy = L93.y - y, q = -Math.log(Math.hypot(dx, dy) / L93.c) / L93.n; let s = Math.tanh(q);
  for (let i = 0; i < 6; i++) s = Math.tanh(q + L93.e * Math.atanh(L93.e * s));
  return [3 + Math.atan(dx / dy) / L93.n * 180 / Math.PI, Math.asin(s) * 180 / Math.PI];
}
// Repère local autour d'un point de la carte. `vers` et `de` : depuis et vers Mercator. `l` : le point en local. `m` : passage
// linéaire vers Mercator, pour dessiner. `k` : mètres par unité Mercator. Hors de France métropolitaine, un plan local remplace le Lambert-93.
function creerRepere(o) {
  const [lon, lat] = deMerc(...o), lambert = lon > -6 && lon < 10.5 && lat > 41 && lat < 51.5, r = { o, lambert };
  if (lambert) {
    r.o93 = versLambert(lon, lat).map((v) => Math.round(v / 100) * 100);
    r.vers = ([x, y]) => { const p = versLambert(...deMerc(x, y)); return [p[0] - r.o93[0], p[1] - r.o93[1]]; };
    r.de = ([x, y]) => versMerc(...deLambert(x + r.o93[0], y + r.o93[1]));
  } else { const k = cosLat(o[1]); r.vers = ([x, y]) => [(x - o[0]) * k, (y - o[1]) * k]; r.de = ([x, y]) => [x / k + o[0], y / k + o[1]]; }
  r.l = r.vers(o); const d = 200, pente = (u, v) => { const a = r.de([r.l[0] + u, r.l[1] + v]), b = r.de([r.l[0] - u, r.l[1] - v]); return [(a[0] - b[0]) / 2 / d, (a[1] - b[1]) / 2 / d]; };
  r.m = [...pente(d, 0), ...pente(0, d)]; r.k = 1 / Math.hypot(r.m[0], r.m[1]);
  return r;
}
const versLocal = (p) => repere.vers(p), deLocal = (p) => repere.de(p);
const contient = (a, b) => a && a.x0 <= b.x0 && a.y0 <= b.y0 && a.x1 >= b.x1 && a.y1 >= b.y1;

function zoneUtile() {
  const [x0, y1] = deEcran([0, 0]), [x1, y0] = deEcran([W, H]), ecran = { x0, y0, x1, y1 }, S = etat.sommets;
  if (!S.length) return vue.z >= Z_RELIEF ? ecran : null;
  const m = MARGE / cosLat(S[0].y), X = S.map((s) => s.x), Y = S.map((s) => s.y);
  const axe = { x0: Math.min(...X) - m, y0: Math.min(...Y) - m, x1: Math.max(...X) + m, y1: Math.max(...Y) + m };
  const tout = { x0: Math.min(x0, axe.x0), y0: Math.min(y0, axe.y0), x1: Math.max(x1, axe.x1), y1: Math.max(y1, axe.y1) };
  return vue.z >= Z_RELIEF && Math.max(tout.x1 - tout.x0, tout.y1 - tout.y0) * cosLat(S[0].y) < 2500 ? tout : axe;
}
function suivreRelief() { clearTimeout(attente); attente = setTimeout(lireRelief, 250); }
async function lireRelief() {
  const u = zoneUtile();
  if (!u || contient(zone, u)) return;
  const n = ++lecture, m = 0.1 * Math.max(u.x1 - u.x0, u.y1 - u.y0), z = { x0: u.x0 - m, y0: u.y0 - m, x1: u.x1 + m, y1: u.y1 + m };
  etatRelief = "Lecture du relief"; inviter();
  try {
    const o = [(z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2], r = creerRepere(o), grille = await telecharger(z, r);
    if (n !== lecture) return;
    etatRelief = grille ? "" : "L'IGN n'a pas de relief ici";
    zone = z;
    if (grille) { repere = r; releve = grille; courbes = Moteur.relief(grille); tracesCourbes = null; calculer(); }
  } catch (e) {
    if (n !== lecture) return;
    etatRelief = "Le relief de l'IGN ne répond pas"; setTimeout(suivreRelief, 5000);
  }
  inviter(); redessiner();
}
async function telecharger(z, r) {
  const [lon0, lat0] = deMerc(z.x0, z.y0), [lon1, lat1] = deMerc(z.x1, z.y1);
  let mieux = null;
  for (const [couche, niveau] of MODELES) {
    // Un nœud par pixel de la grille du service : demandée ailleurs, elle rend des marches d'escalier.
    let d = 360 / 256 / 2 ** niveau; while (Math.max(lon1 - lon0, lat1 - lat0) / d > 1024) d *= 2;
    const i0 = Math.floor((lon0 + 180) / d), i1 = Math.ceil((lon1 + 180) / d), j0 = Math.floor((90 - lat1) / d), j1 = Math.ceil((90 - lat0) / d), nx = i1 - i0, ny = j1 - j0;
    const rep = await fetch("https://data.geopf.fr/wms-r/wms?" + new URLSearchParams({ SERVICE: "WMS", VERSION: "1.3.0", REQUEST: "GetMap", LAYERS: couche, STYLES: "", CRS: "EPSG:4326", BBOX: [90 - j1 * d, i0 * d - 180, 90 - j0 * d, i1 * d - 180].join(), WIDTH: nx, HEIGHT: ny, FORMAT: "image/x-bil;bits=32" }));
    if (!rep.ok) throw new Error("HTTP " + rep.status);
    const lu = new Float32Array(await rep.arrayBuffer()), part = lu.reduce((s, a) => s + (a > -500), 0) / lu.length;
    if (part > (mieux ? mieux.part + 0.1 : 0)) {
      mieux = { part, ...redresser(lu, nx, ny, (i, j) => versMerc((i0 + 0.5 + i) * d - 180, 90 - (j0 + 0.5 + j) * d), ([x, y]) => { const [lon, lat] = deMerc(x, y); return [(lon + 180) / d - i0 - 0.5, (90 - lat) / d - j0 - 0.5]; }, r) };
    }
    if (part > 0.9) break;
  }
  return mieux;
}
// Grille du service, en degrés et du nord au sud, relue aux nœuds d'une grille du repère local, du sud au nord.
function redresser(lu, nx, ny, lieu, rang, r) {
  const C = [[0, 0], [nx - 1, 0], [0, ny - 1], [nx - 1, ny - 1]].map((c) => r.vers(lieu(...c))), X = C.map((c) => c[0]), Y = C.map((c) => c[1]), o = [Math.min(...X), Math.min(...Y)];
  const pas = [dist(C[0], C[1]) / (nx - 1), dist(C[0], C[2]) / (ny - 1)], mx = Math.floor((Math.max(...X) - o[0]) / pas[0]) + 1, my = Math.floor((Math.max(...Y) - o[1]) / pas[1]) + 1, z = new Float32Array(mx * my).fill(NaN);
  // Position exacte tous les 32 nœuds, interpolée entre eux.
  const P = 32, bx = Math.ceil(mx / P) + 1, B = []; for (let j = 0; j <= my + P; j += P) for (let i = 0; i < bx; i++) B.push(rang(r.de([o[0] + i * P * pas[0], o[1] + j * pas[1]])));
  for (let j = 0; j < my; j++) for (let i = 0; i < mx; i++) {
    const a = i / P | 0, b = j / P | 0, s = i / P - a, t = j / P - b, q = b * bx + a, au = (c) => (B[q][c] * (1 - s) + B[q + 1][c] * s) * (1 - t) + (B[q + bx][c] * (1 - s) + B[q + bx + 1][c] * s) * t, u = au(0), v = au(1);
    if (u < 0 || v < 0 || u > nx - 1 || v > ny - 1) continue;
    const m = Math.min(nx - 2, u | 0), n = Math.min(ny - 2, v | 0), e = u - m, f = v - n, k = n * nx + m, w = [lu[k], lu[k + 1], lu[k + nx], lu[k + nx + 1]]; if (Math.min(...w) < -500) continue;
    z[j * mx + i] = (w[0] * (1 - e) + w[1] * e) * (1 - f) + (w[2] * (1 - e) + w[3] * e) * f;
  }
  return { o, pas, nx: mx, z };
}
