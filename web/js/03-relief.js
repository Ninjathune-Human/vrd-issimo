// Relief : une grille d'altitudes de l'IGN couvre l'axe et la vue, relue quand on en sort.
const MODELES = [
  ["IGNF_LIDAR-HD_MNT_ELEVATION.ELEVATIONGRIDCOVERAGE.WGS84G", 17],
  ["ELEVATION.ELEVATIONGRIDCOVERAGE.HIGHRES", 15],
];
const Z_RELIEF = 15.5, MARGE = 130; // zoom où le relief de la vue est lu ; terrain lu autour de l'axe (m)
let zone = null;      // { x0, y0, x1, y1 } en Mercator
let repere = null;    // origine Mercator et échelle du repère local
let releve = null;    // grille d'altitudes : { o, pas, nx, z }, du sud au nord
let courbes = null, tracesCourbes = null, etatRelief = "", lecture = 0, attente = 0;
const versLocal = ([x, y]) => [(x - repere.o[0]) * repere.k, (y - repere.o[1]) * repere.k];
const deLocal = ([x, y]) => [x / repere.k + repere.o[0], y / repere.k + repere.o[1]];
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
    const o = [(z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2], r = { o, k: cosLat(o[1]) }, grille = await telecharger(z, r);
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
      const local = (lon, lat) => { const [x, y] = versMerc(lon, lat); return [(x - r.o[0]) * r.k, (y - r.o[1]) * r.k]; };
      const o = local((i0 + 0.5) * d - 180, 90 - (j1 - 0.5) * d), e = local((i1 - 0.5) * d - 180, 90 - (j0 + 0.5) * d), alt = new Float32Array(lu.length);
      for (let j = 0; j < ny; j++) alt.set(lu.subarray((ny - 1 - j) * nx, (ny - j) * nx), j * nx); // du sud au nord
      mieux = { part, o, pas: [(e[0] - o[0]) / (nx - 1), (e[1] - o[1]) / (ny - 1)], nx, z: alt };
    }
    if (part > 0.9) break;
  }
  return mieux;
}
