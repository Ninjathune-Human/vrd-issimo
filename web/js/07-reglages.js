// Outils, calques et panneau de réglages : le projet, ou le sommet ou l'alignement choisi.
const lireNombre = (t) => { const v = parseFloat(t.replace(/\s/g, "").replace(",", ".")); return isFinite(v) ? v : null; };
const ecrireNombre = (v, d) => v.toLocaleString("fr-FR", { maximumFractionDigits: d, useGrouping: false });
const creer = (nom, props = {}, ...enfants) => { const e = Object.assign(document.createElement(nom), props); e.append(...enfants); return e; };
const chevron = () => { const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"); s.setAttribute("viewBox", "0 0 20 20"); s.setAttribute("aria-hidden", "true"); s.innerHTML = '<path d="m6 8 4 4 4-4"/>'; return s; };

function ligneNombre({ nom, unite, valeur, auto, facteur = 1, decimales = 2, min = -Infinity, max = Infinity, aide, change }) {
  const i = creer("input", { type: "text", inputMode: "decimal", autocomplete: "off", value: valeur == null ? "" : ecrireNombre(valeur * facteur, decimales), placeholder: auto == null ? "" : "Auto, " + ecrireNombre(auto * facteur, decimales) });
  i.setAttribute("aria-label", nom);
  i.addEventListener("focus", () => i.select());
  i.addEventListener("keydown", (e) => { if (e.key === "Enter") i.blur(); });
  i.addEventListener("change", () => {
    const v = lireNombre(i.value);
    if (v === null && auto === undefined) { majReglages(); return; } // un réglage sans valeur automatique garde la sienne
    change(v === null ? undefined : Math.max(min, Math.min(max, v)) / facteur); calculer(); valider();
  });
  return creer("div", { className: "ligne", title: aide || "" }, creer("span", { textContent: nom }), creer("label", { className: "champ" }, i, unite));
}
function ligneListe({ nom, options, valeur, aide, change }) {
  const s = creer("select"); s.setAttribute("aria-label", nom);
  for (const [v, t] of options) s.append(creer("option", { value: v, textContent: t, selected: String(v) === String(valeur) }));
  s.addEventListener("change", () => { change(s.value); calculer(); valider(); });
  return creer("div", { className: "ligne", title: aide || "" }, creer("span", { textContent: nom }), creer("span", { className: "liste" }, s, chevron()));
}
const bouton = (t, f) => creer("button", { className: "petit", type: "button", textContent: t, onclick: f });
const TALUS = [[0.5, "2/1"], [2 / 3, "3/2"], [1, "1/1"], [1.5, "2/3"], [2, "1/2"], [5, "1/5"], [10, "1/10"]];
const proche = (v) => TALUS.reduce((m, t) => (Math.abs(t[0] - v) < Math.abs(m - v) ? t[0] : m), 1);

const fonction = () => (FONCTIONS.find((f) => f[2] === etat.reglages.chaussee && f[3] === etat.reglages.accotement) || [""])[0];
function majReglages() {
  const corps = $("#rg-corps"), R = etat.reglages, titre = (t) => creer("h3", { textContent: t }), simple = (cle, o) => ligneNombre({ ...o, valeur: R[cle], change: (v) => { R[cle] = v; } });
  corps.textContent = "";
  if (choix && choix.type === "sommet") {
    const s = etat.sommets[choix.i], r = plan && plan.raccords[choix.i], n = plan && plan.noeuds.find((q) => q.sommet === (r ? r.meneur : choix.i)), bout = choix.i === 0 || choix.i === etat.sommets.length - 1;
    const poser = (c) => (v) => { if (v === undefined) delete s[c]; else s[c] = v; };
    $("#rg-titre").textContent = `Sommet ${choix.i + 1}`;
    if (!bout) corps.append(
      ligneNombre({ nom: "Rayon", unite: "m", valeur: s.r, auto: r ? r.r : null, decimales: 0, min: plan ? plan.r_min : 0, max: 10000, aide: plan ? `Au moins ${nb(plan.r_min)} m pour ce type de voie` : "", change: poser("r") }),
      ...(r && r.lacet ? [] : [ligneNombre({ nom: "Clothoïde", unite: "m", valeur: s.lc, auto: r ? r.lc : null, decimales: 0, min: 0, max: 1000, change: poser("lc") })]),
      ligneNombre({ nom: "Surlargeur", unite: "m", valeur: s.sl, auto: r ? r.sl : null, min: 0, max: 10, aide: "Ajoutée à la chaussée, côté intérieur du virage", change: poser("sl") }));
    corps.append(ligneNombre({ nom: "Altitude", unite: "m", valeur: s.z, auto: n ? n.z : null, min: -10, max: 5000, change: poser("z") }), creer("div", { className: "actions" }, bouton("Supprimer le sommet", () => supprimerSommet(choix.i))));
  } else if (choix) {
    const s = etat.sommets[choix.i], P = plan ? plan.pentes.filter((q) => q.cote === choix.i) : [], z = P.length && plan.noeuds.find((q) => q.s === P[0].s0), z1 = P.length && plan.noeuds.find((q) => q.s === P.at(-1).s1);
    $("#rg-titre").textContent = `Alignement ${choix.i + 1}`;
    corps.append(ligneNombre({ nom: "Pente", unite: "%", valeur: s.p, auto: P.length ? (z1.z - z.z) / (z1.s - z.s) : null, facteur: 100, min: -30, max: 30, aide: "Positive si l'axe monte dans le sens du tracé", change: (v) => { if (v === undefined) delete s.p; else s.p = v; } }),
      creer("div", { className: "actions" }, bouton("Ajouter un sommet", () => {
        const a = s, b = etat.sommets[choix.i + 1]; etat.sommets.splice(choix.i + 1, 0, { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, ...(a.p === undefined ? {} : { p: a.p }) });
        choix = { type: "sommet", i: choix.i + 1 }; calculer(); valider();
      })));
  } else {
    $("#rg-titre").textContent = "Projet";
    corps.append(
      ligneListe({ nom: "Type de voie", options: Object.entries(VOIES).map(([k, v]) => [k, v.nom]), valeur: R.voie, aide: "Relief difficile, R1 et R2 : ARP 2022. Desserte : valeurs usuelles, à vérifier avec le règlement local", change: (v) => { R.voie = v; R.chaussee = VOIES[v].chaussee; R.accotement = VOIES[v].accotement; } }),
      ...(R.voie !== "montagne" ? [] : [
        ligneListe({ nom: "Fonctions", options: [...FONCTIONS.map((f) => [f[0], f[1]]), ...(fonction() ? [] : [["", "Sur mesure"]])], valeur: fonction(), aide: "Largeurs d'une route neuve. Faible trafic : moins de 2 000 véhicules et 100 poids lourds par jour", change: (v) => { const f = FONCTIONS.find((q) => q[0] === v); if (f) [, , R.chaussee, R.accotement] = f; } }),
        ligneListe({ nom: "Vitesse", options: [30, 40, 50, 60].map((v) => [v, `${v} km/h`]), valeur: R.vitesse, aide: "Donne les rayons du profil en long", change: (v) => { R.vitesse = +v; } }),
        ligneListe({ nom: "Hiver", options: [["non", "Sans neige"], ["oui", "Neige ou verglas"]], valeur: R.neige ? "oui" : "non", aide: "Pente maximale de 10 %, ou 8 % avec neige ou verglas", change: (v) => { R.neige = v === "oui"; } }),
        ligneListe({ nom: "Lacets", options: [["partage", "Partagés"], ["semi", "Semi-remorque"], ["autocar", "Autocar"]], valeur: R.lacets, aide: "Partagés : un poids lourd prend les 8 m de chaussée. Sinon, le véhicule choisi reste dans sa voie", change: (v) => { R.lacets = v; } })]),
      ligneNombre({ nom: "Pente maximale", unite: "%", valeur: R.pente_max, auto: plan ? plan.pente_max : null, facteur: 100, min: 1, max: 30, change: (v) => { R.pente_max = v; } }),
      ...(plan && plan.pente_lacet ? [ligneNombre({ nom: "Pente en lacet", unite: "%", valeur: R.pente_lacet, auto: plan.pente_lacet, facteur: 100, decimales: 1, min: 1, max: 30, aide: "À l'axe. Par défaut, la pente maximale est tenue au bord intérieur", change: (v) => { R.pente_lacet = v; } })] : []),
      ligneNombre({ nom: "Rayon minimal", unite: "m", valeur: R.r_min, auto: plan ? plan.r_min : null, decimales: 1, min: 5, max: 1000, aide: "À l'axe", change: (v) => { R.r_min = v; } }),
      ligneListe({ nom: "Extrémités", options: [["oui", "Au terrain"], ["non", "Libres"]], valeur: R.extremites ? "oui" : "non", aide: "Au terrain : l'axe part et arrive au niveau du sol", change: (v) => { R.extremites = v === "oui"; } }),
      titre("Profil en travers"),
      simple("chaussee", { nom: "Chaussée", unite: "m", min: 2, max: 30 }), simple("accotement", { nom: "Accotement", unite: "m", min: 0, max: 10 }),
      simple("devers", { nom: "Pente transversale", unite: "%", facteur: 100, min: 0, max: 7 }), simple("structure", { nom: "Structure", unite: "m", min: 0, max: 2, aide: "Épaisseur de chaussée, terrassée sous le projet" }),
      titre("Terrassements"),
      ligneListe({ nom: "Talus de déblai", options: TALUS, valeur: proche(R.talus_deblai), aide: "Base sur hauteur", change: (v) => { R.talus_deblai = +v; } }), ligneListe({ nom: "Talus de remblai", options: TALUS.slice(0, 3), valeur: proche(R.talus_remblai), aide: "Base sur hauteur", change: (v) => { R.talus_remblai = +v; } }),
      simple("decapage", { nom: "Terre végétale", unite: "m", min: 0, max: 1, aide: "Épaisseur décapée, hors déblai" }), simple("reemploi", { nom: "Déblais réutilisés", unite: "%", facteur: 100, decimales: 0, min: 0, max: 150 }));
    if (etat.sommets.length) corps.append(creer("div", { className: "actions" }, bouton("Effacer l'axe", () => { etat.sommets = []; tracer(false); valider(); })));
  }
}
function ouvrirReglages(oui) { $("#rg-tete").setAttribute("aria-expanded", String(oui)); $("#rg-corps").hidden = !oui; $("#reglages").classList.toggle("ouvert", oui); }
$("#rg-tete").addEventListener("click", () => { if (choix) choisir(null); else ouvrirReglages($("#rg-corps").hidden); });

function majOutils() {
  $("#b-axe").lastElementChild.textContent = trace ? "Terminer" : etat.sommets.length ? "Prolonger" : "Tracer l'axe";
  $("#b-undo").disabled = histoire.avant.length < 2; $("#b-redo").disabled = !histoire.apres.length; $("#b-fit").disabled = !etat.sommets.length;
  toile.classList.toggle("trace", trace);
}
$("#b-axe").addEventListener("click", () => { quitter3D(); tracer(!trace); if (trace && innerWidth <= 760) ouvrirReglages(false); });
$("#b-undo").addEventListener("click", annuler); $("#b-redo").addEventListener("click", retablir); $("#b-fit").addEventListener("click", cadrer);
function ouvrirCalques(oui) { $("#calques").hidden = !oui; $("#b-calques").setAttribute("aria-expanded", String(oui)); }
$("#b-calques").addEventListener("click", () => ouvrirCalques($("#calques").hidden));
function majCalques() { for (const b of $("#fond").children) b.setAttribute("aria-pressed", String(b.dataset.v === calques.fond)); for (const c of document.querySelectorAll("[data-calque]")) c.checked = calques[c.dataset.calque]; enregistrer(); redessiner(); if (EN3D) vue3.suivre(); }
$("#fond").addEventListener("click", (e) => { if (e.target.dataset.v) { calques.fond = e.target.dataset.v; majCalques(); } });
for (const c of document.querySelectorAll("[data-calque]")) c.addEventListener("change", () => { calques[c.dataset.calque] = c.checked; majCalques(); });

// Marges prises par les panneaux : gauche, haut, bas, droite.
function placeLibre() { const tel = innerWidth <= 760; return { g: 40, h: tel ? 230 : 80, b: $("#profil").hidden ? 40 : $("#profil").offsetHeight + 40, d: tel || $("#rg-corps").hidden ? 40 : 360 }; }
// Le projet tient dans la partie de la carte que les panneaux laissent libre.
function cadrer() {
  if (EN3D) { vue3.cadrer(true); return; }
  const S = etat.sommets; if (!S.length) return;
  const { g, h, b, d } = placeLibre();
  const X = S.map((s) => s.x), Y = S.map((s) => s.y), x0 = Math.min(...X), x1 = Math.max(...X), y0 = Math.min(...Y), y1 = Math.max(...Y);
  const r = Math.max((x1 - x0) / Math.max(80, W - g - d), (y1 - y0) / Math.max(80, H - h - b), parPixel(19)) * 1.15;
  vue.z = Math.log2(2 * DEMI / 256 / r); vue.x = (x0 + x1) / 2 + (d - g) / 2 * r; vue.y = (y0 + y1) / 2 - (b - h) / 2 * r; vueChangee();
}
// Une seule consigne à la fois, tant qu'elle est utile.
let message = "", finMessage = 0;
function signaler(t) { message = t; clearTimeout(finMessage); finMessage = setTimeout(() => { message = ""; inviter(); }, 3500); inviter(); }
function inviter() {
  const n = etat.sommets.length, t = message || etatRelief || (trace ? (vue.z < Z_RELIEF ? "Zoomez pour tracer" : !n ? "Touchez la carte pour poser le début de l'axe" : n === 1 ? "Posez le sommet suivant" : "") : n ? "" : vue.z < Z_RELIEF ? "Cherchez un lieu" : "Tracez l'axe de la voie");
  $("#invite").hidden = !t; $("#invite").textContent = t;
}
