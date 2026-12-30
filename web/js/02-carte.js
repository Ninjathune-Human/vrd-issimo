// Carte plein écran, en Web Mercator : tuiles de la Géoplateforme (data.geopf.fr), recherche de lieu.
const RT = 6378137, DEMI = Math.PI * RT;
const versMerc = (lon, lat) => [lon * Math.PI / 180 * RT, RT * Math.log(Math.tan(Math.PI / 4 + lat * Math.PI / 360))];
const deMerc = (x, y) => [x / RT * 180 / Math.PI, (2 * Math.atan(Math.exp(y / RT)) - Math.PI / 2) * 180 / Math.PI];
const cosLat = (y) => 1 / Math.cosh(y / RT);
const FONDS = {
  photo: { nom: "ORTHOIMAGERY.ORTHOPHOTOS", style: "normal", format: "image/jpeg", max: 19, tms: "PM_0_19" },
  plan: { nom: "GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2", style: "normal", format: "image/png", max: 19, tms: "PM_0_19" },
  lidar: { nom: "IGNF_LIDAR-HD_MNT_ELEVATION.ELEVATIONGRIDCOVERAGE.SHADOW", style: "normal", format: "image/png", max: 18, tms: "PM_0_18" },
};
const CADASTRE = { nom: "CADASTRALPARCELS.PARCELLAIRE_EXPRESS", style: "PCI vecteur", format: "image/png", max: 19, tms: "PM_0_19" };

const toile = $("#plan"), ctx = toile.getContext("2d");
let W = 0, H = 0, DPR = 1;
const vue = { x: versMerc(2.6, 46.6)[0], y: versMerc(2.6, 46.6)[1], z: 6 };
const parPixel = (z = vue.z) => 2 * DEMI / (256 * 2 ** z);
const versEcran = ([x, y]) => { const r = parPixel(); return [W / 2 + (x - vue.x) / r, H / 2 - (y - vue.y) / r]; };
const deEcran = ([x, y]) => { const r = parPixel(); return [vue.x + (x - W / 2) * r, vue.y - (y - H / 2) * r]; };

let demande = 0;
function redessiner() { if (!demande) demande = requestAnimationFrame(() => { demande = 0; dessiner(); }); }

const tuiles = new Map();
function tuile(L, z, x, y) {
  const cle = `${L.nom}/${z}/${x}/${y}`;
  let t = tuiles.get(cle);
  if (!t) {
    t = new Image(); t.crossOrigin = "anonymous"; // la vue 3D recopie les tuiles
    t.onload = () => { t.pret = true; redessiner(); };
    t.src = urlTuile(L, z, x, y);
    tuiles.set(cle, t);
    if (tuiles.size > 600) tuiles.delete(tuiles.keys().next().value);
  }
  return t;
}
const urlTuile = (L, z, x, y) => `https://data.geopf.fr/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=${L.nom}&STYLE=${encodeURIComponent(L.style)}&TILEMATRIXSET=${L.tms}&TILEMATRIX=${z}&TILEROW=${y}&TILECOL=${x}&FORMAT=${L.format}`;
function dessinerTuiles(L) {
  const tz = Math.max(0, Math.min(L.max, Math.round(vue.z + Math.log2(Math.min(2, DPR))))), n = 2 ** tz, r = parPixel(), c = 256 * 2 ** (vue.z - tz);
  const [x0, y1] = deEcran([0, 0]), [x1, y0] = deEcran([W, H]), rang = (v) => Math.max(0, Math.min(n - 1, Math.floor(v / (2 * DEMI) * n)));
  for (let ty = rang(DEMI - y1); ty <= rang(DEMI - y0); ty++) for (let tx = rang(x0 + DEMI); tx <= rang(x1 + DEMI); tx++) {
    const sx = W / 2 + (tx / n * 2 * DEMI - DEMI - vue.x) / r, sy = H / 2 - (DEMI - ty / n * 2 * DEMI - vue.y) / r, t = tuile(L, tz, tx, ty);
    if (t.pret) { ctx.drawImage(t, sx, sy, c + 0.6, c + 0.6); continue; }
    for (let k = 1; k <= 5 && tz >= k; k++) { // tuile parente en attendant
      const p = tuiles.get(`${L.nom}/${tz - k}/${tx >> k}/${ty >> k}`), f = 2 ** k, q = 256 / f;
      if (p && p.pret) { ctx.drawImage(p, (tx % f) * q, (ty % f) * q, q, q, sx, sy, c + 0.6, c + 0.6); break; }
    }
  }
}
function zoomer(p, z) {
  const a = deEcran(p); vue.z = Math.max(5, Math.min(21, z)); const b = deEcran(p);
  vue.x += a[0] - b[0]; vue.y += a[1] - b[1]; vueChangee();
}
function vueChangee() { redessiner(); suivreRelief(); inviter(); }

// Recherche : adresse, lieu, ou coordonnées « lat, lon ».
const ZOOMS = { housenumber: 18, street: 17, locality: 16, municipality: 15 };
let lieux = [], choisi = 0, minuterie = 0, requete = null;
async function chercher(q) {
  if (requete) requete.abort();
  if (q.length < 3) { montrerLieux(null); return; }
  const c = q.match(/^(-?\d+[.,]\d+)\s*[,; ]\s*(-?\d+[.,]\d+)$/);
  if (c) { montrerLieux([{ nom: q, detail: "Coordonnées", lat: +c[1].replace(",", "."), lon: +c[2].replace(",", "."), z: 17 }]); return; }
  requete = new AbortController();
  try {
    const r = await fetch("https://data.geopf.fr/geocodage/search?" + new URLSearchParams({ q, index: "address,poi", limit: 6, autocomplete: 1 }), { signal: requete.signal });
    if (!r.ok) throw new Error(r.status);
    montrerLieux(((await r.json()).features || []).map(({ properties: p, geometry: g }) => ({
      nom: p.label || [].concat(p.toponym || p.name)[0], detail: p.context || [].concat(p.city || [])[0] || "", lon: g.coordinates[0], lat: g.coordinates[1], z: ZOOMS[p.type] || 16,
    })));
  } catch (e) { if (e.name !== "AbortError") montrerLieux([], "La recherche de l'IGN ne répond pas"); }
}
function montrerLieux(l, message = "Aucun lieu trouvé") {
  const boite = $("#results"); lieux = l || []; choisi = 0;
  boite.hidden = !l; $("#q").setAttribute("aria-expanded", String(!!l)); boite.textContent = "";
  if (l && !l.length) boite.append(Object.assign(document.createElement("p"), { textContent: message }));
  lieux.forEach((x, i) => {
    const b = document.createElement("button"); b.type = "button"; b.setAttribute("role", "option"); b.setAttribute("aria-selected", String(i === 0));
    b.append(Object.assign(document.createElement("b"), { textContent: x.nom }), Object.assign(document.createElement("small"), { textContent: x.detail }));
    b.onclick = () => aller(x); boite.append(b);
  });
}
function aller(x) { montrerLieux(null); $("#q").value = x.nom; $("#q").blur(); [vue.x, vue.y] = versMerc(x.lon, x.lat); vue.z = x.z; vueChangee(); }
$("#q").addEventListener("input", (e) => { clearTimeout(minuterie); minuterie = setTimeout(() => chercher(e.target.value.trim()), 220); });
$("#q").addEventListener("keydown", (e) => {
  e.stopPropagation();
  if (e.key === "Enter" && lieux[choisi]) aller(lieux[choisi]);
  else if (e.key === "Escape") { montrerLieux(null); e.target.blur(); }
  else if ((e.key === "ArrowDown" || e.key === "ArrowUp") && lieux.length) {
    e.preventDefault(); choisi = (choisi + (e.key === "ArrowDown" ? 1 : lieux.length - 1)) % lieux.length;
    [...$("#results").children].forEach((b, i) => b.setAttribute("aria-selected", String(i === choisi)));
  }
});
