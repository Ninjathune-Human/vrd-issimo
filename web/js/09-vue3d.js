// Vue 3D : le terrain relevé, découpé sous l'emprise, et le projet posé dedans. Axonométrie et gestes de Parkimo.
const lisse = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);
const AUTOUR = 70; // terrain montré autour de l'emprise (m)

class Vue3D {
  constructor(T, cv) {
    this.T = T; this.cv = cv; this.tactile = matchMedia("(pointer: coarse)").matches;
    const r = this.r = new T.WebGLRenderer({ canvas: cv, antialias: true, powerPreference: "high-performance" });
    r.setPixelRatio(Math.min(devicePixelRatio || 1, 2)); r.shadowMap.enabled = true; r.shadowMap.type = T.PCFShadowMap; r.shadowMap.autoUpdate = false;
    this.s = new T.Scene(); this.cam = new T.OrthographicCamera(-1, 1, 1, -1, 1, 20000);
    this.ciel = new T.HemisphereLight(0xFFFFFF, 0xCFD2CE, 1.3); this.ciel.position.set(0, 0, 1); this.soleil = new T.DirectionalLight(0xFFFFFF, 2.4);
    const o = this.soleil.shadow, c = this.tactile ? 2048 : 4096; this.soleil.castShadow = true; o.mapSize.set(c, c); o.bias = -0.0004; o.normalBias = 0.05;
    this.sol = new T.Group(); this.projet = new T.Group(); this.bati = new T.Group(); this.s.add(this.ciel, this.soleil, this.soleil.target, this.sol, this.bati, this.projet);
    this.matieres = new Map(); this.tuiles = new Map(); this.vu = {}; this.vue = { x: 0, y: 0, z: 0, s: 2, az: 0, el: 1.5, mx: 0, my: 0 };
    new ResizeObserver(() => { if (EN3D) { this.taille(); this.rendre(); } }).observe(cv);
    this.gestes();
  }
  // Altitude du terrain, entre les quatre nœuds voisins.
  au(x, y) {
    const r = releve, ny = r.z.length / r.nx, u = Math.max(0, Math.min(r.nx - 1.001, (x - r.o[0]) / r.pas[0])), v = Math.max(0, Math.min(ny - 1.001, (y - r.o[1]) / r.pas[1]));
    const i = u | 0, j = v | 0, s = u - i, t = v - j, z = (a, b) => { const c = r.z[(j + b) * r.nx + i + a]; return c > -500 ? c : this.bas || 0; };
    return (z(0, 0) * (1 - s) + z(1, 0) * s) * (1 - t) + (z(0, 1) * (1 - s) + z(1, 1) * s) * t;
  }
  matiere(couleur, cran = 0) { // `cran` : posé sur ce qui est dessous
    const k = couleur + cran; if (!this.matieres.has(k)) this.matieres.set(k, new this.T.MeshLambertMaterial({ color: couleur, side: this.T.DoubleSide, polygonOffset: true, polygonOffsetFactor: -cran, polygonOffsetUnits: -20 * cran })); return this.matieres.get(k);
  }
  maille(t, matiere, ombre = true) {
    const T = this.T, g = new T.BufferGeometry(); g.setAttribute("position", new T.Float32BufferAttribute(t, 3)); g.computeVertexNormals();
    const m = new T.Mesh(g, matiere); m.receiveShadow = true; m.castShadow = ombre; return m;
  }
  traits(l, couleur, opacite = 1) { const T = this.T, g = new T.BufferGeometry(); g.setAttribute("position", new T.Float32BufferAttribute(l, 3)); return new T.LineSegments(g, new T.LineBasicMaterial({ color: couleur, transparent: opacite < 1, opacity: opacite })); }
  vider(g) { for (const o of g.children) { o.geometry.dispose(); if (o.isLineSegments || o.userData.propre) { if (o.material.map) o.material.map.dispose(); o.material.dispose(); } } g.clear(); }
  quad(t, a, b, c, d) { t.push(...a, ...b, ...c, ...a, ...c, ...d); }

  // ---------------------------------------------------------------- projet
  construire() {
    this.vider(this.projet); const S = plan.stations, lots = { route: [], accotement: [], deblai: [], remblai: [], mur: [], marque: [] }, plis = [];
    const l = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k), haut = (p, e = 0.02) => [p[0], p[1], p[2] + e];
    for (let i = 1; i < S.length; i++) {
      const p = S[i - 1], q = S[i], bande = (t, a, b) => this.quad(t, p.q[a], q.q[a], q.q[b], p.q[b]);
      bande(lots.route, 2, 3); bande(lots.route, 3, 4); bande(lots.accotement, 1, 2); bande(lots.accotement, 4, 5);
      for (const [c, a, b] of [[0, 0, 1], [1, 5, 6]]) bande(lots[q.mur[c] && p.mur[c] ? "mur" : q.deblai[c] ? "deblai" : "remblai"], a, b);
      // Un talus arrêté avant le terrain finit sur un mur.
      for (const [c, k] of [[0, 0], [1, 6]]) if (p.ouvert[c] || q.ouvert[c]) { const f = (o) => [o.q[k][0], o.q[k][1], this.au(o.q[k][0], o.q[k][1])]; this.quad(lots.mur, p.q[k], q.q[k], f(q), f(p)); }
      for (const k of [1, 5]) plis.push(...haut(p.q[k]), ...haut(q.q[k]));
    }
    // Marquage : rives continues, axe en tirets de 3 m tous les 10 m.
    const rive = (k, sens) => { for (let i = 1; i < S.length; i++) { const f = (o) => l(o.q[k], o.q[3], sens / Math.max(1, Math.hypot(o.q[k][0] - o.q[3][0], o.q[k][1] - o.q[3][1]))); this.quad(lots.marque, haut(f(S[i - 1])), haut(f(S[i])), haut(l(S[i].q[k], f(S[i]), 0.4)), haut(l(S[i - 1].q[k], f(S[i - 1]), 0.4))); } };
    rive(2, 0.25); rive(4, 0.25);
    for (let s = 2; s + 3 < plan.longueur; s += 10) for (let u = s; u < s + 3; u += 1) { const f = (v) => { const c = surAxe(v), n = [Math.sin(c.d) * 0.07, -Math.cos(c.d) * 0.07]; return [-1, 1].map((e) => [c.p[0] + n[0] * e, c.p[1] + n[1] * e, c.z + 0.02]); }, [a, b] = f(u), [d, c] = f(u + 1); this.quad(lots.marque, a, b, c, d); }
    for (const [nom, couleur, cran] of [["route", "#5B6265", 1], ["accotement", "#C9CDC6", 1], ["deblai", TEINTES.deblai, 0], ["remblai", TEINTES.remblai, 0], ["mur", "#B9B6AE", 0], ["marque", "#FFFFFF", 3]]) if (lots[nom].length) this.projet.add(this.maille(lots[nom], this.matiere(couleur, cran), nom !== "marque"));
    this.projet.add(this.traits(plis, "#171C1A", 0.35));
  }
  marquer() {
    if (this.repere) { this.projet.remove(this.repere); this.repere.geometry.dispose(); this.repere.material.dispose(); this.repere = null; }
    if (curseur === null || !complet()) return;
    const q = plan.stations.reduce((m, s) => (Math.abs(s.s - curseur) < Math.abs(m.s - curseur) ? s : m)).q, t = [];
    for (let i = 1; i < 7; i++) { const [a, b] = [q[i - 1], q[i]], e = (p, z) => [p[0], p[1], p[2] + z]; this.quad(t, e(a, 0.1), e(b, 0.1), e(b, 2.5), e(a, 2.5)); }
    this.repere = this.maille(t, new this.T.MeshBasicMaterial({ color: TEINTES.accent, side: this.T.DoubleSide, transparent: true, opacity: 0.55 }), false); this.projet.add(this.repere);
  }

  // ---------------------------------------------------------------- terrain
  cadre() {
    const E = emprise(), X = E.map((p) => p[0]), Y = E.map((p) => p[1]), r = releve, ny = r.z.length / r.nx, arrondi = (v) => Math.round(v / 20) * 20;
    return [Math.max(r.o[0], arrondi(Math.min(...X) - AUTOUR)), Math.max(r.o[1], arrondi(Math.min(...Y) - AUTOUR)), Math.min(r.o[0] + (r.nx - 1) * r.pas[0], arrondi(Math.max(...X) + AUTOUR)), Math.min(r.o[1] + (ny - 1) * r.pas[1], arrondi(Math.max(...Y) + AUTOUR))];
  }
  terrain(B) {
    this.vider(this.sol); const T = this.T, [x0, y0, x1, y1] = B, w = x1 - x0, h = y1 - y0, pas = Math.max(releve.pas[0], Math.sqrt(w * h / (this.tactile ? 40000 : 120000)));
    const g = new T.PlaneGeometry(w, h, Math.ceil(w / pas), Math.ceil(h / pas)), P = g.attributes.position; let bas = Infinity;
    for (let i = 0; i < P.count; i++) { const x = P.getX(i) + x0 + w / 2, y = P.getY(i) + y0 + h / 2, z = this.au(x, y); bas = Math.min(bas, z); P.setXYZ(i, x, y, z); }
    g.computeVertexNormals(); this.bas = bas;
    this.toile = this.peindre(B); const tx = new T.CanvasTexture(this.toile); tx.colorSpace = T.SRGBColorSpace; tx.anisotropy = 8;
    const m = new T.Mesh(g, new T.MeshLambertMaterial({ map: tx, alphaTest: 0.5, side: T.DoubleSide, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 20 })); m.userData.propre = true; m.receiveShadow = m.castShadow = true; this.sol.add(m); this.texture = tx;
    // Tranche de la maquette.
    const t = [], pied = Math.min(bas, ...plan.stations.map((s) => s.z)) - 6, C = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    C.forEach((a, i) => { const c = C[(i + 1) % 4], n = Math.ceil(Math.hypot(c[0] - a[0], c[1] - a[1]) / pas), f = (k) => [a[0] + (c[0] - a[0]) * k / n, a[1] + (c[1] - a[1]) * k / n]; for (let k = 0; k < n; k++) { const [p, q] = [f(k), f(k + 1)]; this.quad(t, [...p, pied], [...q, pied], [...q, this.au(...q)], [...p, this.au(...p)]); } });
    this.sol.add(this.maille(t, this.matiere("#A79C88"), false));
  }
  // Fond de carte et courbes, vus du dessus ; troué sous l'emprise, où le projet prend la place du terrain.
  peindre(B) {
    const [x0, y0, x1, y1] = B, k = Math.min((this.tactile ? 2048 : 4096) / Math.max(x1 - x0, y1 - y0), 12), c = document.createElement("canvas"), g = c.getContext("2d");
    c.width = Math.round((x1 - x0) * k); c.height = Math.round((y1 - y0) * k); g.fillStyle = "#EDEEEA"; g.fillRect(0, 0, c.width, c.height);
    const local = () => g.setTransform(k, 0, 0, -k, -x0 * k, y1 * k), K = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(deLocal), a = [Math.min(...K.map((p) => p[0])), Math.max(...K.map((p) => p[1]))], b = [Math.max(...K.map((p) => p[0])), Math.min(...K.map((p) => p[1]))];
    for (const L of [FONDS[calques.fond], calques.cadastre && CADASTRE]) if (L) {
      const z = Math.min(L.max, Math.max(12, Math.ceil(Math.log2(2 * DEMI / 256 * k * repere.k)))), n = 2 ** z, cote = 2 * DEMI / n;
      for (let ty = Math.floor((DEMI - a[1]) / cote); ty <= Math.floor((DEMI - b[1]) / cote); ty++) for (let tx = Math.floor((a[0] + DEMI) / cote); tx <= Math.floor((b[0] + DEMI) / cote); tx++) {
        const im = this.tuile(L, z, tx, ty); if (!im.pret) continue; const [p, q, r] = [[0, 0], [1, 0], [0, 1]].map(([i, j]) => { const c = versLocal([(tx + i) * cote - DEMI, DEMI - (ty + j) * cote]); return [(c[0] - x0) * k, (y1 - c[1]) * k]; }), c = 256; g.setTransform((q[0] - p[0]) / c, (q[1] - p[1]) / c, (r[0] - p[0]) / c, (r[1] - p[1]) / c, p[0], p[1]); g.drawImage(im, 0, 0, c + 0.4, c + 0.4);
      }
    }
    g.setTransform(1, 0, 0, 1, 0, 0); if (calques.courbes && courbes) { local(); const f = tracerCourbes(), clair = calques.fond === "photo"; g.strokeStyle = clair ? "rgba(255, 255, 255, .75)" : "rgba(122, 67, 19, .7)"; for (const [i, l] of [[0, 0.18], [1, 0.4]]) { g.lineWidth = Math.max(l, (i ? 2 : 1) / k); g.stroke(f[i]); } }
    local(); g.globalCompositeOperation = "destination-out"; g.lineWidth = 0.05; g.lineJoin = "round"; g.fill(this.trou); g.stroke(this.trou);
    return c;
  }
  tuile(L, z, x, y) {
    const cle = [L.nom, z, x, y].join("/"); let t = this.tuiles.get(cle);
    if (!t) { t = new Image(); t.crossOrigin = "anonymous"; t.onload = () => { t.pret = true; clearTimeout(this.arrivage); this.arrivage = setTimeout(() => { if (EN3D && complet()) this.repeindre(); }, 120); }; t.src = urlTuile(L, z, x, y); this.tuiles.set(cle, t); if (this.tuiles.size > 500) this.tuiles.delete(this.tuiles.keys().next().value); }
    return t;
  }
  repeindre() { const g = this.toile.getContext("2d"), c = this.peindre(this.B); g.setTransform(1, 0, 0, 1, 0, 0); g.globalCompositeOperation = "source-over"; g.clearRect(0, 0, c.width, c.height); g.drawImage(c, 0, 0); this.texture.needsUpdate = true; this.rendre(); }
  // Bâtiments de la BD TOPO, à leur hauteur.
  async batir() {
    const zoneLue = zone; if (this.zoneBatie === zoneLue) return; this.zoneBatie = zoneLue;
    try {
      const [w, s] = deMerc(zoneLue.x0, zoneLue.y0), [e, n] = deMerc(zoneLue.x1, zoneLue.y1);
      const r = await fetch("https://data.geopf.fr/wfs/ows?" + new URLSearchParams({ SERVICE: "WFS", VERSION: "2.0.0", REQUEST: "GetFeature", TYPENAMES: "BDTOPO_V3:batiment", OUTPUTFORMAT: "application/json", COUNT: "1000", BBOX: `${s},${w},${n},${e},urn:ogc:def:crs:EPSG::4326` }));
      if (!r.ok) throw new Error(r.status); this.batis = (await r.json()).features || []; if (EN3D && complet()) { this.poserBatis(); this.r.shadowMap.needsUpdate = true; this.rendre(); }
    } catch (e) { this.zoneBatie = null; }
  }
  poserBatis() {
    this.vider(this.bati); const { Vector2, ShapeUtils } = this.T, libres = [], touches = [], l = [], [x0, y0, x1, y1] = this.B; ctx.save(); ctx.setTransform(1, 0, 0, 1, 0, 0);
    for (const f of this.batis || []) for (const G of f.geometry.type === "Polygon" ? [f.geometry.coordinates] : f.geometry.coordinates) {
      const R = G.map((a) => a.slice(0, -1).map((c) => versLocal(versMerc(c[0], c[1])))); if (R[0].some((p) => p[0] < x0 || p[0] > x1 || p[1] < y0 || p[1] > y1)) continue;
      const bas = Math.min(...R[0].map((p) => this.au(...p))), z = bas + (f.properties.hauteur || 6), P = R.flat(), t = R[0].some((p) => ctx.isPointInPath(this.trou, p[0], p[1])) ? touches : libres;
      for (const q of ShapeUtils.triangulateShape(R[0].map((p) => new Vector2(...p)), R.slice(1).map((a) => a.map((p) => new Vector2(...p))))) for (const i of q) t.push(...P[i], z);
      for (const a of R) a.forEach((p, i) => { const q = a[(i + 1) % a.length]; this.quad(t, [...p, bas - 1], [...q, bas - 1], [...q, z], [...p, z]); l.push(...p, z, ...q, z, ...p, bas, ...p, z); });
    }
    ctx.restore();
    if (libres.length) this.bati.add(this.maille(libres, this.matiere("#F4F3F0")));
    if (touches.length) { const m = this.maille(touches, new this.T.MeshLambertMaterial({ color: TEINTES.projet, side: this.T.DoubleSide, transparent: true, opacity: 0.3, depthWrite: false }), false); m.receiveShadow = false; m.userData.propre = true; this.bati.add(m); }
    if (l.length) this.bati.add(this.traits(l, "#171C1A", 0.35));
  }

  // ---------------------------------------------------------------- suivi du projet
  suivre(tout = false) {
    if (!complet()) return;
    this.construire(); this.marquer(); this.batir();
    // Pendant un geste, le terrain se recoupe dès que la main s'arrête.
    clearTimeout(this.pause);
    if (tout) this.recouper(); else this.pause = setTimeout(() => { if (EN3D && complet()) { this.recouper(); this.rendre(); } }, 120);
    this.r.shadowMap.needsUpdate = true; this.rendre();
  }
  recouper() {
    // Emprise, profil par profil : le terrain y disparaît, et les bâtiments touchés se voient à travers.
    this.trou = new Path2D(); const S = plan.stations;
    for (let i = 1; i < S.length; i++) { [S[i - 1].q[0], S[i].q[0], S[i].q[3], S[i].q[6], S[i - 1].q[6], S[i - 1].q[3]].forEach((p, k) => (k ? this.trou.lineTo(p[0], p[1]) : this.trou.moveTo(p[0], p[1]))); this.trou.closePath(); }
    const B = this.cadre(), cle = B.join() + releve.o; this.B = B;
    if (cle !== this.vu.cle) { this.terrain(B); this.eclairer(B); this.vu.cle = cle; } else this.repeindre();
    this.poserBatis();
    this.r.shadowMap.needsUpdate = true;
  }
  eclairer(B) {
    const c = [(B[0] + B[2]) / 2, (B[1] + B[3]) / 2], D = Math.hypot(B[2] - B[0], B[3] - B[1]) / 2 + 20, z = this.au(...c), o = this.soleil.shadow.camera;
    this.s.background = new this.T.Color(matchMedia("(prefers-color-scheme: dark)").matches ? "#1A1F1D" : "#DDE3E0");
    this.soleil.target.position.set(...c, z); this.soleil.position.set(c[0] - D, c[1] - D * 0.55, z + D * 1.4); Object.assign(o, { left: -D, right: D, top: D, bottom: -D, near: 0.5, far: D * 5 }); o.updateProjectionMatrix();
  }

  // ---------------------------------------------------------------- caméra : point visé, pixels par mètre, azimut, hauteur, décalage de l'image
  axes() { const { az, el } = this.vue, e = Math.min(1.5705, el), c = Math.cos(az), s = Math.sin(az); return { d: [c, s, 0], h: [-s * Math.sin(e), c * Math.sin(e), Math.cos(e)], fr: [-s * Math.cos(e), c * Math.cos(e), -Math.sin(e)] }; }
  placer() {
    const v = this.vue, { h, fr } = this.axes(), c = this.cam, L = 8000; c.position.set(v.x - fr[0] * L, v.y - fr[1] * L, v.z - fr[2] * L); c.up.set(...h); c.lookAt(v.x, v.y, v.z);
    c.left = (-this.w / 2 + v.mx) / v.s; c.right = (this.w / 2 + v.mx) / v.s; c.top = (this.h / 2 - v.my) / v.s; c.bottom = (-this.h / 2 - v.my) / v.s; c.near = L - 4000; c.far = L + 4000; c.updateProjectionMatrix();
  }
  taille() { this.w = this.cv.clientWidth || 1; this.h = this.cv.clientHeight || 1; this.r.setSize(this.w, this.h, false); }
  rendre() {
    if (this.image || !EN3D) return;
    this.image = requestAnimationFrame((t) => {
      this.image = 0; const c = this.cible;
      if (c) { c.t0 ??= t; const k = Math.min(1, (t - c.t0) / c.ms), e = lisse(k); for (const q in c.vers) this.vue[q] = q === "s" ? c.de.s * (c.vers.s / c.de.s) ** e : c.de[q] + (c.vers[q] - c.de[q]) * e; if (k >= 1) { this.cible = null; c.fin && c.fin(); } else this.rendre(); }
      if (EN3D) { this.placer(); this.r.render(this.s, this.cam); }
    });
  }
  aller(vers, ms, fin) { if (!ms || matchMedia("(prefers-reduced-motion: reduce)").matches) { Object.assign(this.vue, vers); this.cible = null; fin && fin(); } else this.cible = { de: { ...this.vue }, vers, ms, fin }; this.rendre(); }
  // La pose qui montre la même chose que le plan : à la verticale, le nord en haut, à la même échelle.
  // Le nord de la carte et celui du Lambert-93 diffèrent de quelques degrés.
  aplomb() { const m = versLocal([vue.x, vue.y]), n = versLocal([vue.x, vue.y + 100]), nord = Math.atan2(m[0] - n[0], n[1] - m[1]); return { x: m[0], y: m[1], z: this.au(...m), s: 1 / (repere.k * parPixel()), az: nord + Math.round((this.vue.az - nord) / (2 * Math.PI)) * 2 * Math.PI, el: 1.5705, mx: 0, my: 0 }; }
  // Le projet entier dans la partie libre de l'écran, vu depuis l'aval.
  cadrer(anime) {
    const S = plan.stations, P = S.flatMap((s) => [s.q[0], s.q[6]]), B = this.B, c = [(B[0] + B[2]) / 2, (B[1] + B[3]) / 2], e = 30, g = [this.au(c[0] + e, c[1]) - this.au(c[0] - e, c[1]), this.au(c[0], c[1] + e) - this.au(c[0], c[1] - e)];
    let az = Math.hypot(...g) > 1 ? Math.atan2(-g[0], g[1]) + 0.35 : -0.6; az += Math.round((this.vue.az - az) / (2 * Math.PI)) * 2 * Math.PI;
    const avant = this.vue; this.vue = { ...avant, az, el: 0.72 }; const { d, h } = this.axes(); this.vue = avant;
    const sc = (u, v) => u[0] * v[0] + u[1] * v[1] + u[2] * v[2], X = P.map((q) => sc(q, d)), Y = P.map((q) => sc(q, h)), [ax, bx, ay, by] = [Math.min(...X), Math.max(...X), Math.min(...Y), Math.max(...Y)], o = P[0], m = o.map((v, i) => v + d[i] * ((ax + bx) / 2 - X[0]) + h[i] * ((ay + by) / 2 - Y[0]));
    const F = placeLibre(); this.aller({ x: m[0], y: m[1], z: m[2], s: 0.92 * Math.min((this.w - F.g - F.d) / (bx - ax + 1), (this.h - F.h - F.b) / (by - ay + 1)), az, el: 0.72, mx: (F.d - F.g) / 2, my: (F.b - F.h) / 2 }, anime ? 900 : 0);
  }
  toucher(x, y) {
    const T = this.T, R = this.rayon ||= new T.Raycaster(), b = this.cv.getBoundingClientRect(); this.placer(); this.cam.updateMatrixWorld(); R.setFromCamera(new T.Vector2((x - b.left) / this.w * 2 - 1, 1 - (y - b.top) / this.h * 2), this.cam);
    const c = R.intersectObjects(this.projet.children.filter((o) => o.isMesh && o !== this.repere), false)[0];
    curseur = c ? plan.stations.reduce((m, s) => { const e = Math.hypot(s.q[3][0] - c.point.x, s.q[3][1] - c.point.y); return e < m.e ? { e, s: s.s } : m; }, { e: Infinity }).s : null; majProfil(); this.marquer(); this.rendre();
  }

  // ---------------------------------------------------------------- gestes : un doigt tourne, deux doigts déplacent, zooment et pivotent
  point(px, py) { // sur le plan horizontal du point visé
    const b = this.cv.getBoundingClientRect(), v = this.vue, { d, h, fr } = this.axes(); if (fr[2] > -0.03) return null;
    const u = (px - b.left - this.w / 2 + v.mx) / v.s, w = (this.h / 2 - (py - b.top) - v.my) / v.s, t = -h[2] * w / fr[2]; return [v.x + d[0] * u + h[0] * w + fr[0] * t, v.y + d[1] * u + h[1] * w + fr[1] * t];
  }
  glisser(de, vers) { const a = this.point(...de), b = this.point(...vers); if (a && b) { this.vue.x += a[0] - b[0]; this.vue.y += a[1] - b[1]; } }
  zoomer(k, p) { const a = this.point(...p); this.vue.s = Math.min(150, Math.max(0.15, this.vue.s / k)); const b = this.point(...p); if (a && b) { this.vue.x += a[0] - b[0]; this.vue.y += a[1] - b[1]; } }
  tourner(da, de) { this.vue.az += da; this.vue.el = Math.min(1.5705, Math.max(0.08, this.vue.el + de)); }
  gestes() {
    const D = new Map(), cv = this.cv, paire = () => { const [a, b] = [...D.values()]; return { l: dist(a, b), a: Math.atan2(b[1] - a[1], b[0] - a[0]), m: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }; };
    cv.addEventListener("pointerdown", (e) => { montrerLieux(null); ouvrirCalques(false); ouvrirAlertes(false); cv.setPointerCapture(e.pointerId); this.cible = null; D.set(e.pointerId, [e.clientX, e.clientY, e.button || e.shiftKey]); this.appui = D.size === 1 && !e.button ? point(e) : null; });
    cv.addEventListener("pointermove", (e) => {
      const p = D.get(e.pointerId); if (!p) return; const q = [e.clientX, e.clientY, p[2]];
      if (this.appui && dist(q, this.appui) > 5) this.appui = null;
      if (D.size === 1) { D.set(e.pointerId, q); if (p[2]) this.glisser(p, q); else this.tourner((p[0] - q[0]) * 0.006, (q[1] - p[1]) * 0.005); }
      else if (D.size === 2) { const a = paire(); D.set(e.pointerId, q); const b = paire(); this.glisser(a.m, b.m); this.zoomer(a.l / Math.max(1, b.l), b.m); this.tourner(Math.atan2(Math.sin(b.a - a.a), Math.cos(b.a - a.a)), 0); }
      this.rendre();
    });
    for (const n of ["pointerup", "pointercancel"]) cv.addEventListener(n, (e) => { if (n === "pointerup" && D.size === 1 && this.appui) this.toucher(e.clientX, e.clientY); D.delete(e.pointerId); });
    cv.addEventListener("contextmenu", (e) => e.preventDefault());
    cv.addEventListener("wheel", (e) => { e.preventDefault(); this.cible = null; this.zoomer(Math.exp(e.deltaY * (e.deltaMode ? 0.04 : 0.0012)), [e.clientX, e.clientY]); this.rendre(); }, { passive: false });
    cv.addEventListener("keydown", (e) => { const k = { ArrowLeft: [-0.1, 0], ArrowRight: [0.1, 0], ArrowUp: [0, 0.08], ArrowDown: [0, -0.08] }[e.key], z = { "+": 0.9, "-": 1.1 }[e.key]; if (!k && !z) return; e.preventDefault(); if (k) this.tourner(...k); else this.vue.s /= z; this.rendre(); });
  }
}

// ---------------------------------------------------------------- bascule entre le plan et la 3D
function majVues() { for (const b of $("#vues").children) b.setAttribute("aria-pressed", String((b.dataset.v === "3d") === EN3D)); $("#vues").lastElementChild.disabled = !EN3D && !complet(); }
async function ouvrir3D() {
  const b = $("#vues").lastElementChild; if (EN3D || b.getAttribute("aria-busy") === "true" || !complet()) return;
  if (trace) tracer(false);
  if (!vue3) {
    b.setAttribute("aria-busy", "true");
    try { vue3 = new Vue3D(await import("three"), $("#vue3d")); } catch (e) { signaler(navigator.onLine ? "Cet appareil n'affiche pas la 3D" : "La vue 3D a besoin d'internet à sa première ouverture"); }
    b.removeAttribute("aria-busy"); if (!vue3 || !complet()) return;
  }
  EN3D = true; $("#vue3d").hidden = false; majVues(); vue3.taille(); vue3.suivre(true); vue3.vue.az = 0; Object.assign(vue3.vue, vue3.aplomb()); vue3.cadrer(true);
}
function quitter3D(anime) {
  if (!EN3D) return;
  const fin = () => { EN3D = false; $("#vue3d").hidden = true; majVues(); redessiner(); };
  if (anime && complet()) vue3.aller(vue3.aplomb(), 500, fin); else fin();
}
$("#vues").addEventListener("click", (e) => { if (e.target.dataset.v === "3d") ouvrir3D(); else if (e.target.dataset.v) quitter3D(true); });
