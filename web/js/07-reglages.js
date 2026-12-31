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
// Texte libre, avec des propositions.
function ligneTexte({ nom, valeur, propositions, aide, change }) {
  const i = creer("input", { type: "text", autocomplete: "off", value: valeur }), l = creer("datalist", { id: "propositions" }, ...propositions.map((value) => creer("option", { value })));
  i.setAttribute("aria-label", nom); i.setAttribute("list", l.id); i.addEventListener("keydown", (e) => { if (e.key === "Enter") i.blur(); });
  // Le champ se vide le temps de choisir, sinon la liste ne montre que ce qui ressemble au nom en place.
  i.addEventListener("focus", () => { i.placeholder = i.value; i.value = ""; }); i.addEventListener("blur", () => { if (!i.value.trim()) i.value = i.placeholder; });
  i.addEventListener("change", () => { const v = i.value.trim(); if (v) { change(v); calculer(); valider(); } });
  return creer("div", { className: "ligne", title: aide || "" }, creer("span", { textContent: nom }), creer("label", { className: "champ texte" }, i, l, chevron()));
}
const bouton = (t, f) => creer("button", { className: "petit", type: "button", textContent: t, onclick: f });
function ligneBascule({ nom, valeur, aide, change }) {
  const i = creer("input", { type: "checkbox", className: "bascule", checked: valeur });
  i.addEventListener("change", () => { change(i.checked); calculer(); valider(); });
  return creer("label", { className: "ligne", title: aide || "" }, creer("span", { textContent: nom }), i);
}
// Abscisse : des mètres, ou un numéro de profil.
function ligneAbscisse(nom, valeur, change) {
  const l = ligneNombre({ nom, unite: "m", valeur, aide: "Des mètres, ou un numéro de profil : P4", change: () => {} }), i = l.querySelector("input"), neuf = i.cloneNode(); i.replaceWith(neuf);
  neuf.addEventListener("focus", () => neuf.select()); neuf.addEventListener("keydown", (e) => { if (e.key === "Enter") neuf.blur(); });
  neuf.addEventListener("change", () => { const p = neuf.value.trim().match(/^p\s*(\d+)$/i), q = p && plan.tabulation.find((t) => t.n === +p[1]), v = p ? q && q.s : lireNombre(neuf.value); if (v === null || v === undefined) { majReglages(); return; } change(Math.max(0, Math.min(plan.longueur, v))); calculer(); valider(); });
  return l;
}
// Talus : hauteur sur base, écrits base/hauteur. Un mur garde un fruit de 1/1000, que Covadis sait lire.
const TALUS = [[0.5, "2/1"], [2 / 3, "3/2"], [1, "1/1"], [1.5, "2/3"], [2, "1/2"], [5, "1/5"], [10, "1/10"]].map(([p, t]) => ({ p, t }));
const mur = (nom) => ({ p: 1000, nom, t: nom + ", 1/1000" });
const DEBLAIS = [...TALUS, mur("Berlinoise"), mur("Paroi clouée"), mur("Mur")], REMBLAIS = [...TALUS.slice(0, 3), mur("Terre armée"), mur("Mur")];
const nomTalus = (L, v) => (v.nom ? v.nom : (L.find((q) => Math.abs(q.p - v.p) < 0.01) || { t: "1/" + nb(v.p, 1) }).t);
function ligneTalus(nom, L, v, change) {
  const i = L.findIndex((q) => Math.abs(q.p - v.p) < 0.01 && (q.nom || null) === (v.nom || null));
  return ligneListe({ nom, options: L.map((q, n) => [n, q.t]), valeur: i, aide: "Base sur hauteur. Un mur a un fruit de 1/1000", change: (n) => change({ p: L[n].p, ...(L[n].nom ? { nom: L[n].nom } : {}) }) });
}

// ---- Sections de talus. Une section touchée pour la première fois n'existe qu'une fois modifiée.
const bornesSection = () => (choix.i === null ? [choix.neuve.s0, choix.neuve.s1] : plan.sections[choix.i] || [0, 0]);
function choisirTalus(cote, n) {
  const S = plan.stations, i = S[n].section[cote]; if (i !== null) { choisir({ type: "section", i }); return; }
  const pareil = (s) => s.section[cote] === null && s.deblai[cote] === S[n].deblai[cote]; let a = n, b = n; while (a > 0 && pareil(S[a - 1])) a--; while (b < S.length - 1 && pareil(S[b + 1])) b++;
  proposerSection(S[a].s, S[b].s, cote === 0, cote === 1);
}
function proposerSection(s0, s1, gauche, droite) {
  const R = etat.reglages, v = (p, nom) => ({ p, ...(nom ? { nom } : {}) });
  choisir({ type: "section", i: null, neuve: { s0, s1, gauche, droite, deblai: v(R.talus_deblai, R.nom_deblai), remblai: v(R.talus_remblai, R.nom_remblai) } });
}
function modifierSection(change) {
  if (choix.i === null) { const { s0, s1, ...reste } = choix.neuve; etat.sections.push({ ...reste, de: enPlan(s0), a: enPlan(s1) }); choix = { type: "section", i: etat.sections.length - 1 }; }
  Object.assign(etat.sections[choix.i], change);
}
const coteSection = (s) => (s.gauche && s.droite ? "deux" : s.gauche ? "gauche" : "droite");
const resumerSection = (s, i) => { const [a, b] = plan.sections[i], c = { deux: "Deux côtés", gauche: "Gauche", droite: "Droite" }[coteSection(s)]; return `${c}, ${reperer(a)} à ${reperer(b)}`; };

const ligneRayonLong = (n, o) => (n && n.min ? [ligneNombre({ nom: "Rayon en long", unite: "m", valeur: o.rv, auto: n.r || n.min, decimales: 0, min: 10, max: 50000, aide: `Cercle entre les deux pentes. Au moins ${nb(n.min)} m à ${etat.reglages.vitesse} km/h`, change: (v) => { if (v === undefined) delete o.rv; else o.rv = v; } })] : []);
function exporter() {
  const [date, heure] = new Date(Date.now() - new Date().getTimezoneOffset() * 6e4).toISOString().slice(0, 19).split("T");
  const a = creer("a", { href: URL.createObjectURL(archiver(Moteur.appeler("exporter_json", { e0: repere.o93[0], n0: repere.o93[1], date, heure }), date, heure)), download: "vrd-issimo-covadis.zip" });
  a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}
// Archive ZIP sans compression.
const CRC = Uint32Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xEDB88320 ^ (n >>> 1) : n >>> 1; return n; });
function archiver(fichiers, date, heure) {
  const [an, mois, jour] = date.split("-").map(Number), [h, m, s] = heure.split(":").map(Number), moment = [h << 11 | m << 5 | s >> 1, (an - 1980) << 9 | mois << 5 | jour], corps = [], table = []; let place = 0, taille = 0;
  const entete = (champs) => { const o = new Uint8Array(champs.reduce((l, c) => l + c[0], 0)), v = new DataView(o.buffer); let i = 0; for (const [n, x] of champs) { n === 4 ? v.setUint32(i, x, true) : v.setUint16(i, x, true); i += n; } return o; };
  for (const [nom, texte] of fichiers) {
    const n = new TextEncoder().encode(nom), d = new TextEncoder().encode(texte); let c = -1; for (const b of d) c = CRC[(c ^ b) & 255] ^ (c >>> 8);
    const commun = [[2, 20], [2, 0x800], [2, 0], [2, moment[0]], [2, moment[1]], [4, ~c >>> 0], [4, d.length], [4, d.length], [2, n.length], [2, 0]];
    corps.push(entete([[4, 0x04034B50], ...commun]), n, d); table.push(entete([[4, 0x02014B50], [2, 20], ...commun, [2, 0], [2, 0], [2, 0], [4, 0], [4, place]]), n); place += 30 + n.length + d.length; taille += 46 + n.length;
  }
  return new Blob([...corps, ...table, entete([[4, 0x06054B50], [2, 0], [2, 0], [2, fichiers.length], [2, fichiers.length], [4, taille], [4, place], [2, 0]])], { type: "application/zip" });
}
// Volets du projet : un seul ouvert à la fois. Replié, chacun montre l'essentiel de son réglage.
let ouvert = "voie";
function volet(cle, nom, resume, ...contenu) {
  const corps = creer("div", { id: "volet-" + cle, inert: ouvert !== cle }, creer("div", {}, ...contenu)), tete = creer("button", { type: "button", className: "volet-tete", onclick: () => ouvrirVolet(ouvert === cle ? null : cle) }, creer("b", { textContent: nom }), creer("small", { textContent: resume }), chevron());
  tete.setAttribute("aria-expanded", String(ouvert === cle)); tete.setAttribute("aria-controls", corps.id);
  return creer("section", { className: "volet" }, tete, corps);
}
function ouvrirVolet(cle) {
  ouvert = cle;
  for (const v of document.querySelectorAll(".volet")) { const oui = v.lastChild.id === "volet-" + cle; v.firstChild.setAttribute("aria-expanded", String(oui)); v.lastChild.inert = !oui; if (oui) v.lastChild.addEventListener("transitionend", () => v.scrollIntoView({ block: "nearest" }), { once: true }); }
}
const fonction = () => (FONCTIONS.find((f) => f[2] === etat.reglages.chaussee && f[3] === etat.reglages.accotement) || [""])[0];
function majReglages() {
  const corps = $("#rg-corps"), R = etat.reglages, titre = (t) => creer("h3", { textContent: t }), simple = (cle, o) => ligneNombre({ ...o, valeur: R[cle], change: (v) => { R[cle] = v; } });
  const defile = corps.scrollTop, avant = $("#rg-titre").textContent; corps.textContent = "";
  if (choix && choix.type === "sommet") {
    const s = etat.sommets[choix.i], r = plan && plan.raccords[choix.i], sien = (q) => q.sommet === (r ? r.meneur : choix.i), n = plan && plan.reperes.find(sien), rupture = plan && plan.noeuds.find(sien), bout = choix.i === 0 || choix.i === etat.sommets.length - 1;
    const poser = (c) => (v) => { if (v === undefined) delete s[c]; else s[c] = v; };
    $("#rg-titre").textContent = `Sommet ${choix.i + 1}`;
    if (!bout) corps.append(
      ligneNombre({ nom: "Rayon", unite: "m", valeur: s.r, auto: r ? r.r : null, min: plan ? plan.r_min : 0, max: 10000, aide: plan ? `Au moins ${nb(plan.r_min)} m pour ce type de voie` : "", change: poser("r") }),
      ...(r && r.lacet ? [] : [ligneNombre({ nom: "Clothoïde", unite: "m", valeur: s.lc, auto: r ? r.lc : null, decimales: 0, min: 0, max: 1000, change: poser("lc") })]),
      ligneNombre({ nom: "Surlargeur", unite: "m", valeur: s.sl, auto: r ? r.sl : null, min: 0, max: 10, aide: "Ajoutée à la chaussée, côté intérieur du virage", change: poser("sl") }));
    corps.append(ligneNombre({ nom: "Altitude", unite: "m", valeur: s.z, auto: n ? n.z : null, min: -10, max: 5000, change: poser("z") }), ...ligneRayonLong(rupture, s), creer("div", { className: "actions" }, bouton("Supprimer le sommet", () => supprimerSommet(choix.i))));
  } else if (choix && choix.type === "couche") {
    const i = choix.i, c = R.couches[i], agir = (f) => () => { f(); calculer(); valider(); };
    $("#rg-titre").textContent = `Couche ${i + 1}`;
    corps.append(
      ligneTexte({ nom: "Matériau", valeur: c.nom, propositions: MATERIAUX, aide: "Choisir dans la liste, ou écrire un autre nom", change: (v) => { c.nom = v; } }),
      ligneNombre({ nom: "Épaisseur", unite: "cm", valeur: c.e, facteur: 100, decimales: 1, min: 0.5, max: 200, change: (v) => { c.e = v; } }),
      ligneListe({ nom: "Largeur", options: [["non", "Chaussée"], ["oui", "Avec accotements"]], valeur: c.large ? "oui" : "non", aide: "Surlargeurs des virages comprises", change: (v) => { c.large = v === "oui"; } }),
      creer("div", { className: "actions" }, ...(i ? [bouton("Monter la couche", agir(() => { R.couches.splice(i - 1, 0, ...R.couches.splice(i, 1)); choix.i = i - 1; }))] : []), bouton("Supprimer la couche", agir(() => { R.couches.splice(i, 1); choix = null; }))));
  } else if (choix && !complet()) { choix = null; majReglages();
  } else if (choix && choix.type === "passage") {
    const p = etat.passages[choix.i], s = plan.passages[choix.i], q = plan.tabulation.find((t) => t.passage === choix.i), sien = (t) => t.passage === choix.i, n = plan.reperes.find(sien);
    $("#rg-titre").textContent = "Point de passage" + (q ? " " + nomProfil(q) : "");
    corps.append(
      ligneAbscisse("Abscisse", s, (v) => { [p.x, p.y] = enPlan(v); delete p.auto; }),
      ligneNombre({ nom: "Altitude", unite: "m", valeur: p.z, auto: n ? n.z : null, min: -10, max: 5000, change: (v) => { if (v === undefined) delete p.z; else p.z = v; } }),
      ...ligneRayonLong(plan.noeuds.find(sien), p),
      creer("div", { className: "actions" }, bouton("Supprimer le point", () => supprimerPassage(choix.i))));
  } else if (choix && choix.type === "pente") {
    // Les pentes voisines se fondent ou se séparent d'un calcul à l'autre : on suit celle qui passe au point touché.
    if (!pentesDe(choix.s0, choix.s1).length) { const q = penteA(choix.s); [choix.s0, choix.s1] = [q.s0, q.s1]; }
    const { s0, s1, s } = choix, P = pentesDe(s0, s1), bloquee = P.length > 0 && P.every((q) => q.impose), moyenne = P.reduce((m, q) => m + q.p * (q.s1 - q.s0), 0) / P.reduce((m, q) => m + q.s1 - q.s0, 0);
    $("#rg-titre").textContent = `Pente, ${reperer(P[0].s0)} à ${reperer(P.at(-1).s1)}`;
    corps.append(
      ligneNombre({ nom: "Pente", unite: "%", valeur: bloquee ? moyenne : null, auto: moyenne, facteur: 100, min: -30, max: 30, aide: "Positive si l'axe monte dans le sens du tracé. Une pente saisie est bloquée", change: (v) => { if (v === undefined) liberer(s0, s1); else imposer(s0, s1, v); } }),
      ligneBascule({ nom: "Bloquée", valeur: bloquee, aide: "Une pente bloquée ne change plus quand le reste se rééquilibre", change: (oui) => (oui ? bloquer(s0, s1) : liberer(s0, s1)) }),
      creer("div", { className: "actions" }, bouton("Point de passage", () => ajouterPassage(s)), bouton("Talus", () => proposerSection(P[0].s0, P.at(-1).s1, true, true)), bouton("Sommet", () => ajouterSommet(s))));
  } else if (choix) {
    const neuf = choix.i === null, v = neuf ? choix.neuve : etat.sections[choix.i], [a, b] = bornesSection(), bout = (cle, s) => { if (neuf) { choix.neuve[cle] = s; } else etat.sections[choix.i][cle === "s0" ? "de" : "a"] = enPlan(s); };
    $("#rg-titre").textContent = "Talus de la section";
    corps.append(
      ligneAbscisse("De", a, (s) => bout("s0", s)), ligneAbscisse("À", b, (s) => bout("s1", s)),
      ligneListe({ nom: "Côté", options: [["gauche", "Gauche"], ["droite", "Droite"], ["deux", "Deux côtés"]], valeur: coteSection(v), aide: "Dans le sens du tracé", change: (c) => { const o = { gauche: c !== "droite", droite: c !== "gauche" }; if (neuf) Object.assign(choix.neuve, o); else modifierSection(o); } }),
      ligneTalus("En déblai", DEBLAIS, v.deblai, (d) => modifierSection({ deblai: d })), ligneTalus("En remblai", REMBLAIS, v.remblai, (d) => modifierSection({ remblai: d })));
    if (!neuf) corps.append(creer("div", { className: "actions" }, bouton("Supprimer la section", () => { etat.sections.splice(choix.i, 1); choix = null; calculer(); valider(); })));
  } else {
    $("#rg-titre").textContent = "Projet";
    const T = etat.tabulation, bascule = (nom, cle, aide) => ligneBascule({ nom, valeur: T[cle], aide, change: (v) => { T[cle] = v; } });
    const metre = (i) => complet() && plan.couches.find((m) => m.rang === i), quantite = (i) => { const m = metre(i); return m ? `, ${nb(m.volume)} m³` : ""; }, reste = metre(null);
    const talus = [nomTalus(DEBLAIS, { p: R.talus_deblai, nom: R.nom_deblai }), nomTalus(REMBLAIS, { p: R.talus_remblai, nom: R.nom_remblai })];
    corps.append(volet("voie", "Voie", `${VOIES[R.voie].nom}, ${R.vitesse} km/h`,
      ligneListe({ nom: "Type de voie", options: Object.entries(VOIES).map(([k, v]) => [k, v.nom]), valeur: R.voie, aide: "Relief difficile, R1 et R2 : ARP 2022. Chemin étroit et desserte : valeurs usuelles, à vérifier avec le règlement local", change: (v) => { R.voie = v; R.chaussee = VOIES[v].chaussee; R.accotement = VOIES[v].accotement; R.vitesse = VOIES[v].vitesse; delete R.coordonner; } }),
      ligneListe({ nom: "Vitesse", options: VOIES[R.voie].vitesses.map((v) => [v, `${v} km/h`]), valeur: R.vitesse, aide: "Vitesse de circulation. Elle donne la distance d'arrêt, donc les rayons en long", change: (v) => { R.vitesse = +v; } }),
      ...(R.voie !== "montagne" ? [] : [
        ligneListe({ nom: "Fonctions", options: [...FONCTIONS.map((f) => [f[0], f[1]]), ...(fonction() ? [] : [["", "Sur mesure"]])], valeur: fonction(), aide: "Largeurs d'une route neuve. Faible trafic : moins de 2 000 véhicules et 100 poids lourds par jour", change: (v) => { const f = FONCTIONS.find((q) => q[0] === v); if (f) [, , R.chaussee, R.accotement] = f; } }),
        ligneListe({ nom: "Hiver", options: [["non", "Sans neige"], ["oui", "Neige ou verglas"]], valeur: R.neige ? "oui" : "non", aide: "Pente maximale de 10 %, ou 8 % avec neige ou verglas", change: (v) => { R.neige = v === "oui"; } }),
        ligneListe({ nom: "Lacets", options: [["partage", "Partagés"], ["semi", "Semi-remorque"], ["autocar", "Autocar"]], valeur: R.lacets, aide: "Partagés : un poids lourd prend les 8 m de chaussée. Sinon, le véhicule choisi reste dans sa voie", change: (v) => { R.lacets = v; } })]),
      ligneNombre({ nom: "Rayon minimal", unite: "m", valeur: R.r_min, auto: plan ? plan.r_min : null, decimales: 1, min: 5, max: 1000, aide: "À l'axe", change: (v) => { R.r_min = v; } })),
    volet("long", "Profil en long", plan ? `${ecrireNombre(100 * plan.pente_max, 1)} % au plus` : "",
      ligneNombre({ nom: "Pente maximale", unite: "%", valeur: R.pente_max, auto: plan ? plan.pente_max : null, facteur: 100, min: 1, max: 30, change: (v) => { R.pente_max = v; } }),
      ...(plan && plan.pente_lacet ? [ligneNombre({ nom: "Pente en lacet", unite: "%", valeur: R.pente_lacet, auto: plan.pente_lacet, facteur: 100, decimales: 1, min: 1, max: 30, aide: "À l'axe. Par défaut, la pente maximale est tenue au bord intérieur", change: (v) => { R.pente_lacet = v; } })] : []),
      ligneNombre({ nom: "Rayon saillant", unite: "m", valeur: R.saillant, auto: plan ? plan.saillant : null, decimales: 0, min: 10, max: 50000, aide: `Sommet de côte. À ${R.vitesse} km/h, un obstacle de 0,50 m se voit à la distance d'arrêt${plan ? `, ${nb(plan.arret)} m` : ""}`, change: (v) => { R.saillant = v; } }),
      ligneNombre({ nom: "Rayon rentrant", unite: "m", valeur: R.rentrant, auto: plan ? plan.rentrant : null, decimales: 0, min: 10, max: 50000, aide: `Creux. Accélération verticale limitée à ${!R.voie.startsWith("r") ? "0,5" : "0,3"} m/s²`, change: (v) => { R.rentrant = v; } }),
      ligneListe({ nom: "Extrémités", options: [["oui", "Au terrain"], ["non", "Libres"]], valeur: R.extremites ? "oui" : "non", aide: "Au terrain : l'axe part et arrive au niveau du sol", change: (v) => { R.extremites = v === "oui"; } }),
      ligneBascule({ nom: "Accorder aux virages", valeur: R.coordonner ?? (plan ? plan.coordonne : false), aide: "Rayon en long d'au moins 6 fois le rayon du virage, et pas de point haut qui en cache l'entrée. Augmente un peu les terrassements", change: (v) => { R.coordonner = v; } })),
    volet("travers", "Profil en travers", `${ecrireNombre(R.chaussee, 2)} m`,
      simple("chaussee", { nom: "Chaussée", unite: "m", min: 2, max: 30 }), simple("accotement", { nom: "Accotement", unite: "m", min: 0, max: 10 }),
      simple("devers", { nom: "Dévers", unite: "%", facteur: 100, min: 0, max: 7, aide: "Pente transversale en ligne droite" })),
    volet("couches", "Couches", `${ecrireNombre(epaisseur() * 100, 1)} cm`,
      ...R.couches.map((c, i) => creer("button", { type: "button", className: "rang couche", title: c.large ? "Chaussée et accotements" : "Chaussée", onclick: () => choisir({ type: "couche", i }) },
        creer("i", { style: `background:${teinteCouche(c.nom)}` }), creer("span", { textContent: c.nom }), creer("small", { textContent: `${ecrireNombre(c.e * 100, 1)} cm${quantite(i)}` }), chevron())),
      ...(reste ? [creer("div", { className: "ligne", title: "Remplissage à côté des couches limitées à la chaussée" }, creer("span", { textContent: "Accotements" }), creer("small", { textContent: `${nb(reste.volume)} m³` }))] : []),
      creer("div", { className: "actions" }, bouton("Ajouter une couche", () => { R.couches.push({ nom: "GNT 0/31,5", e: 0.2, large: true }); choix = { type: "couche", i: R.couches.length - 1 }; calculer(); valider(); }))),
    volet("terres", "Terrassements", talus[0] === talus[1] ? `Talus ${talus[0]}` : talus.join(", "),
      ligneTalus("Talus de déblai", DEBLAIS, { p: R.talus_deblai, nom: R.nom_deblai }, (v) => { R.talus_deblai = v.p; R.nom_deblai = v.nom; }), ligneTalus("Talus de remblai", REMBLAIS, { p: R.talus_remblai, nom: R.nom_remblai }, (v) => { R.talus_remblai = v.p; R.nom_remblai = v.nom; }),
      ...(complet() ? etat.sections.map((s, i) => creer("button", { type: "button", className: "rang", title: `Déblai ${nomTalus(DEBLAIS, s.deblai)}, remblai ${nomTalus(REMBLAIS, s.remblai)}`, onclick: () => choisir({ type: "section", i }) }, resumerSection(s, i), chevron())) : []),
      simple("decapage", { nom: "Terre végétale", unite: "m", min: 0, max: 1, aide: "Épaisseur décapée, hors déblai" }), simple("reemploi", { nom: "Déblais réutilisés", unite: "%", facteur: 100, decimales: 0, min: 0, max: 150 }),
      ...(complet() ? [creer("div", { className: "actions" }, bouton("Ajouter une section", () => proposerSection(0, plan.longueur, true, true)))] : [])),
    volet("peignes", "Peignes", complet() ? `${plan.tabulation.length} profils` : "",
      titre("Axe en plan"),
      bascule("Débuts et fins des courbes", "plan", "Limites des droites, des arcs et des clothoïdes"), bascule("Milieux des arcs", "milieux"),
      titre("Profil en long"),
      bascule("Débuts et fins des cercles", "long", "Limites des pentes et des raccordements"), bascule("Points hauts et bas", "extremes"),
      titre("Intervalles restants"),
      ligneNombre({ nom: "Un profil tous les", unite: "m", valeur: T.pas, decimales: 1, min: 0, max: 500, aide: "Compté depuis chaque point caractéristique. 0 : aucun profil intermédiaire", change: (v) => { T.pas = v; } }),
      ligneNombre({ nom: "Écart minimal", unite: "m", valeur: T.mini, decimales: 1, min: 0, max: 100, aide: "Pas de profil intermédiaire plus près que cela du point caractéristique suivant", change: (v) => { T.mini = v; } }),
      titre("Numérotation"),
      ligneNombre({ nom: "Premier numéro", unite: "", valeur: T.premier, decimales: 0, min: 0, max: 9999, change: (v) => { T.premier = Math.round(v); } }),
      ...(complet() ? [creer("div", { className: "actions" }, bouton("Ajouter un point de passage", () => ajouterPassage(curseur === null ? plan.longueur / 2 : curseur)))] : [])));
    corps.append(creer("div", { className: "actions pied" },
      ...(complet() && repere.lambert ? [Object.assign(bouton("Exporter pour Covadis", exporter), { title: "Lambert-93 : LandXML, plan 3D, profil en long, profils types et fiche de reconstruction" })] : []),
      ...(etat.sommets.length ? [bouton("Effacer l'axe", () => { viderAxe(); tracer(false); valider(); })] : [])));
  }
  if ($("#rg-titre").textContent === avant) corps.scrollTop = defile;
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
