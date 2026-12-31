//! Export du projet vers Covadis et AutoCAD : LandXML 1.2 (axe, courbe projet, surfaces), DXF (plan 3D, profil en long, profils types)
//! et fiche de reconstruction. Coordonnées en Lambert-93.

use crate::axe::{Element, Point, Repere};
use crate::long::{altitude, cercle};
use crate::projet::{Etude, Station, Tabule, Talus};
use crate::relief::Relief;
use serde::Deserialize;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fmt::Write;

/// Origine du repère local en Lambert-93, et moment de l'export (`AAAA-MM-JJ`, `HH:MM:SS`).
#[derive(Deserialize, Clone, Debug)]
pub struct Export { pub e0: f64, pub n0: f64, pub date: String, pub heure: String }

/// Demi-largeur de terrain exportée de part et d'autre de l'axe (m), et nombre de points à ne pas dépasser.
const TERRAIN: f64 = 60.0;
const POINTS_TERRAIN: f64 = 40000.0;

/// Les fichiers du projet : nom et contenu.
pub fn exporter(x: &Export, e: &Etude, relief: &Relief) -> Vec<(&'static str, String)> {
    let types = profils_types(e);
    vec![
        ("1-projet.xml", landxml(x, e, relief)), ("2-plan-3d.dxf", plan3d(x, e)), ("3-profil-en-long.dxf", profil_en_long(e)),
        ("4-profils-types.dxf", dessin_types(e, &types)), ("5-reconstruction.txt", fiche(x, e, &types)),
    ]
}

// ---------------------------------------------------------------- surfaces

#[derive(Default)]
struct Surface { points: Vec<[f64; 3]>, faces: Vec<[usize; 3]>, rang: HashMap<[i64; 3], usize> }

impl Surface {
    fn point(&mut self, p: [f64; 3]) -> usize {
        let cle = p.map(|v| (v * 1e4).round() as i64);
        *self.rang.entry(cle).or_insert_with(|| { self.points.push(p); self.points.len() - 1 })
    }

    /// Triangle vu du dessus dans le sens direct ; écarté s'il est plat ou vertical.
    fn face(&mut self, t: [[f64; 3]; 3]) {
        let aire = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
        if aire.abs() < 1e-6 { return; }
        let [a, b, c] = t.map(|p| self.point(p));
        if a != b && b != c && a != c { self.faces.push(if aire > 0.0 { [a, b, c] } else { [a, c, b] }); }
    }
}

/// Bandes tendues entre deux profils : plate-forme (accotement à accotement), ou talus et murs.
fn bandes(stations: &[Station], rangs: &[usize]) -> Surface {
    let mut s = Surface::default();
    for w in stations.windows(2) {
        for &j in rangs {
            let [a, b, c, d] = [w[0].q[j], w[0].q[j + 1], w[1].q[j + 1], w[1].q[j]];
            s.face([a, b, c]);
            s.face([a, c, d]);
        }
    }
    s
}

/// Terrain relevé autour de l'axe, au pas de la grille ou moins serré si le projet est long.
fn terrain(r: &Relief, stations: &[Station]) -> Surface {
    let mut s = Surface::default();
    let axe: Vec<[f64; 2]> = stations.iter().step_by(3).chain(stations.last()).map(|q| [q.q[3][0], q.q[3][1]]).collect();
    let borne = |i: usize, f: fn(f64, f64) -> f64, v: f64| axe.iter().map(|p| p[i]).fold(v, f);
    let (x0, x1) = (borne(0, f64::min, f64::MAX) - TERRAIN, borne(0, f64::max, f64::MIN) + TERRAIN);
    let (y0, y1) = (borne(1, f64::min, f64::MAX) - TERRAIN, borne(1, f64::max, f64::MIN) + TERRAIN);
    let pas = r.pas.map(|p| p * (1..).find(|k| (x1 - x0) * (y1 - y0) / (r.pas[0] * r.pas[1] * (k * k) as f64) < POINTS_TERRAIN).unwrap_or(1) as f64);
    let (nx, ny) = (((x1 - x0) / pas[0]) as usize, ((y1 - y0) / pas[1]) as usize);
    let noeud = |i: usize, j: usize| { let (x, y) = (x0 + i as f64 * pas[0], y0 + j as f64 * pas[1]); r.altitude(x, y).map(|z| [x, y, z]) };
    for j in 0..ny { for i in 0..nx {
        let (x, y) = (x0 + (i as f64 + 0.5) * pas[0], y0 + (j as f64 + 0.5) * pas[1]);
        if axe.iter().all(|p| (p[0] - x).hypot(p[1] - y) > TERRAIN) { continue; }
        if let (Some(a), Some(b), Some(c), Some(d)) = (noeud(i, j), noeud(i + 1, j), noeud(i + 1, j + 1), noeud(i, j + 1)) { s.face([a, b, c]); s.face([a, c, d]); }
    } }
    s
}

// ---------------------------------------------------------------- LandXML

/// Croisement des tangentes aux deux bouts d'une courbe ; `None` si elles sont parallèles.
fn croisement(a: Repere, b: Repere) -> Option<Point> {
    let d = (b.a - a.a).sin();
    if d.abs() < 1e-9 { return None; }
    let t = ((b.x - a.x) * b.a.sin() - (b.y - a.y) * b.a.cos()) / d;
    Some(Point { x: a.x + t * a.a.cos(), y: a.y + t * a.a.sin() })
}

fn landxml(x: &Export, e: &Etude, relief: &Relief) -> String {
    let mut o = String::new();
    // Les coordonnées s'écrivent nord, est, altitude.
    let ne = |p: Point| format!("{:.7} {:.7}", p.y + x.n0, p.x + x.e0);
    let _ = write!(o, concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<LandXML xmlns=\"http://www.landxml.org/schema/LandXML-1.2\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" ",
        "xsi:schemaLocation=\"http://www.landxml.org/schema/LandXML-1.2 http://www.landxml.org/schema/LandXML-1.2/LandXML-1.2.xsd\" version=\"1.2\" date=\"{}\" time=\"{}\" readOnly=\"false\" language=\"French\">\n",
        "<Units><Metric areaUnit=\"squareMeter\" linearUnit=\"meter\" volumeUnit=\"cubicMeter\" temperatureUnit=\"celsius\" pressureUnit=\"milliBars\"/></Units>\n",
        "<CoordinateSystem name=\"RGF93 / Lambert-93\" epsgCode=\"2154\" horizontalDatum=\"RGF93\" verticalDatum=\"NGF-IGN69\"/>\n",
        "<Project name=\"VRD-ISSIMO\"/>\n<Application name=\"VRD-ISSIMO\"/>\n<Alignments>\n<Alignment name=\"Axe 1\" length=\"{:.7}\" staStart=\"0\">\n<CoordGeom>\n"), x.date, x.heure, e.axe.longueur());
    for q in e.axe.elements() { element(&mut o, q, &ne); }
    let _ = write!(o, "</CoordGeom>\n<Profile name=\"Profil en long 1\">\n<ProfSurf name=\"TN\"><PntList2D>");
    for (i, q) in e.stations.iter().enumerate() { let _ = write!(o, "{}{:.4} {:.3}", if i > 0 { " " } else { "" }, q.s, q.tn); }
    o.push_str("</PntList2D></ProfSurf>\n<ProfAlign name=\"Proj 1\">\n");
    for (i, q) in e.long.iter().enumerate() {
        let _ = match cercle(&e.long, i) {
            Some(c) => writeln!(o, "<CircCurve length=\"{:.7}\" radius=\"{}\">{:.7} {:.7}</CircCurve>", c.a - c.de, q.r, q.s, q.z),
            None => writeln!(o, "<PVI>{:.7} {:.7}</PVI>", q.s, q.z),
        };
    }
    o.push_str("</ProfAlign>\n</Profile>\n</Alignment>\n</Alignments>\n<Surfaces>\n");
    for (nom, s) in [("TN", terrain(relief, &e.stations)), ("Projet", bandes(&e.stations, &[1, 2, 3, 4])), ("Talus", bandes(&e.stations, &[0, 5]))] {
        if s.faces.is_empty() { continue; }
        let _ = write!(o, "<Surface name=\"{nom}\"><Definition surfType=\"TIN\"><Pnts>\n");
        for (i, p) in s.points.iter().enumerate() { let _ = writeln!(o, "<P id=\"{}\">{:.4} {:.4} {:.4}</P>", i + 1, p[1] + x.n0, p[0] + x.e0, p[2]); }
        o.push_str("</Pnts><Faces>\n");
        for f in &s.faces { let _ = writeln!(o, "<F>{} {} {}</F>", f[0] + 1, f[1] + 1, f[2] + 1); }
        o.push_str("</Faces></Definition></Surface>\n");
    }
    o.push_str("</Surfaces>\n</LandXML>\n");
    o
}

fn element(o: &mut String, q: &Element, ne: &dyn Fn(Point) -> String) {
    let (a, b) = (q.en(0.0), q.en(q.l));
    let p = |r: Repere| ne(Point { x: r.x, y: r.y });
    let sens = if q.k0 + q.k1 > 0.0 { "ccw" } else { "cw" };
    let pi = croisement(a, b).map_or(String::new(), |p| format!("<PI>{}</PI>", ne(p)));
    let _ = if q.k0 == 0.0 && q.k1 == 0.0 {
        writeln!(o, "<Line length=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start><End>{}</End></Line>", q.l, q.s, p(a), p(b))
    } else if q.k0 == q.k1 {
        let r = 1.0 / q.k0;
        let centre = Point { x: a.x - r * a.a.sin(), y: a.y + r * a.a.cos() };
        writeln!(o, "<Curve rot=\"{sens}\" crvType=\"arc\" radius=\"{:.7}\" length=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start><Center>{}</Center><End>{}</End></Curve>", r.abs(), q.l, q.s, p(a), ne(centre), p(b))
    } else {
        let rayon = |k: f64| if k == 0.0 { "INF".into() } else { format!("{:.7}", 1.0 / k.abs()) };
        let r = 1.0 / q.k0.abs().max(q.k1.abs());
        writeln!(o, "<Spiral length=\"{:.7}\" radiusStart=\"{}\" radiusEnd=\"{}\" rot=\"{sens}\" spiType=\"clothoid\" constant=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start>{pi}<End>{}</End></Spiral>",
            q.l, rayon(q.k0), rayon(q.k1), (r * q.l).sqrt(), q.s, p(a), p(b))
    };
}

// ---------------------------------------------------------------- DXF, format R12 : lu par toutes les versions d'AutoCAD

struct Dxf { o: String, origine: [f64; 2] }

impl Dxf {
    fn nouveau(origine: [f64; 2], calques: &[(&str, u8)]) -> Dxf {
        let mut o = String::from("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n1\n0\nLTYPE\n2\nCONTINUOUS\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n0\nENDTAB\n");
        let _ = write!(o, "0\nTABLE\n2\nLAYER\n70\n{}\n", calques.len() + 1);
        for (nom, couleur) in calques.iter().chain(&[("0", 7)]) { let _ = write!(o, "0\nLAYER\n2\n{nom}\n70\n0\n62\n{couleur}\n6\nCONTINUOUS\n"); }
        o.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        Dxf { o, origine }
    }

    fn fini(mut self) -> String { self.o.push_str("0\nENDSEC\n0\nEOF\n"); self.o }

    fn point(&mut self, rang: usize, p: [f64; 3]) {
        let _ = write!(self.o, "1{rang}\n{:.4}\n2{rang}\n{:.4}\n3{rang}\n{:.4}\n", p[0] + self.origine[0], p[1] + self.origine[1], p[2]);
    }

    /// Polyligne 3D (`genre` 8), ou plane (0) avec ses arcs : chaque point porte la flèche relative de l'arc qui le suit.
    fn polyligne(&mut self, calque: &str, genre: u8, points: &[([f64; 3], f64)]) {
        if points.len() < 2 { return; }
        let _ = write!(self.o, "0\nPOLYLINE\n8\n{calque}\n66\n1\n70\n{genre}\n10\n0.0\n20\n0.0\n30\n0.0\n");
        for (p, arc) in points {
            let _ = write!(self.o, "0\nVERTEX\n8\n{calque}\n");
            self.point(0, *p);
            if genre == 8 { self.o.push_str("70\n32\n"); } else if *arc != 0.0 { let _ = write!(self.o, "42\n{arc:.12}\n"); }
        }
        let _ = write!(self.o, "0\nSEQEND\n8\n{calque}\n");
    }

    fn ligne3d(&mut self, calque: &str, points: impl Iterator<Item = [f64; 3]>) {
        let p: Vec<_> = points.map(|p| (p, 0.0)).collect();
        self.polyligne(calque, 8, &p);
    }

    fn plane(&mut self, calque: &str, points: &[[f64; 2]]) {
        let p: Vec<_> = points.iter().map(|p| ([p[0], p[1], 0.0], 0.0)).collect();
        self.polyligne(calque, 0, &p);
    }

    fn faces(&mut self, calque: &str, s: &Surface) {
        for f in &s.faces {
            let _ = write!(self.o, "0\n3DFACE\n8\n{calque}\n");
            for (rang, i) in [f[0], f[1], f[2], f[2]].into_iter().enumerate() { self.point(rang, s.points[i]); }
        }
    }

    /// Texte centré sur `p` ; `debout` : écrit de bas en haut. Les accents passent en codes, lus quelle que soit la langue du poste.
    fn texte(&mut self, calque: &str, p: [f64; 2], h: f64, debout: bool, t: &str) {
        let mut code = String::new();
        for c in t.chars() { if c.is_ascii() { code.push(c); } else { let _ = write!(code, "\\U+{:04X}", c as u32); } }
        let _ = write!(self.o, "0\nTEXT\n8\n{calque}\n");
        self.point(0, [p[0], p[1], 0.0]);
        let _ = write!(self.o, "40\n{h:.3}\n1\n{code}\n50\n{}\n72\n1\n73\n2\n", if debout { 90 } else { 0 });
        self.point(1, [p[0], p[1], 0.0]);
    }

    /// Lignes de texte entre deux abscisses, réduites jusqu'à tenir.
    fn dans(&mut self, calque: &str, [x0, x1]: [f64; 2], y: f64, lignes: &[String]) {
        let long = lignes.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f64;
        let h = (0.95 * (x1 - x0) / long).min(1.0);
        if h < 0.12 { return; }
        for (i, l) in lignes.iter().enumerate() { self.texte(calque, [(x0 + x1) / 2.0, y + 1.6 * h * ((lignes.len() - 1) as f64 / 2.0 - i as f64)], h, false, l); }
    }
}

fn plan3d(x: &Export, e: &Etude) -> String {
    let mut d = Dxf::nouveau([x.e0, x.n0], &[("VRD_AXE", 1), ("VRD_AXE_DROITES", 3), ("VRD_AXE_COURBES", 4), ("VRD_AXE_3D", 1), ("VRD_AXE_TN", 32), ("VRD_RIVE_G", 7), ("VRD_RIVE_D", 7), ("VRD_ACCOTEMENT_G", 8), ("VRD_ACCOTEMENT_D", 8),
        ("VRD_TALUS_DEBLAI", 30), ("VRD_TALUS_REMBLAI", 94), ("VRD_MUR", 6), ("VRD_PROFILS", 5), ("VRD_NUMEROS", 5), ("VRD_MNT_PROJET", 9), ("VRD_MNT_TALUS", 42)]);
    // Axe en plan : droites et arcs exacts, clothoïdes en segments d'un mètre au plus.
    // Une polyligne entière, à convertir en axe, puis chaque élément à part : droites en vert, courbes en cyan.
    let points = |q: &Element| -> Vec<([f64; 3], f64)> {
        let n = if q.k0 == q.k1 { 1 } else { q.l.ceil() as usize };
        let arc = if q.k0 == q.k1 { (q.k0 * q.l / 4.0).tan() } else { 0.0 };
        (0..=n).map(|i| { let a = q.en(q.l * i as f64 / n as f64); ([a.x, a.y, 0.0], if i < n { arc } else { 0.0 }) }).collect()
    };
    let mut axe: Vec<([f64; 3], f64)> = Vec::new();
    for q in e.axe.elements() { axe.pop(); axe.extend(points(q)); }
    d.polyligne("VRD_AXE", 0, &axe);
    for q in e.axe.elements() { d.polyligne(if q.k0 == 0.0 && q.k1 == 0.0 { "VRD_AXE_DROITES" } else { "VRD_AXE_COURBES" }, 0, &points(q)); }

    let s = &e.stations;
    d.ligne3d("VRD_AXE_3D", s.iter().map(|q| q.q[3]));
    d.ligne3d("VRD_AXE_TN", s.iter().map(|q| [q.q[3][0], q.q[3][1], q.tn]));
    for (rang, calque) in [(2, "VRD_RIVE_G"), (4, "VRD_RIVE_D"), (1, "VRD_ACCOTEMENT_G"), (5, "VRD_ACCOTEMENT_D")] { d.ligne3d(calque, s.iter().map(|q| q.q[rang])); }
    // Pieds de talus, une ligne par sens ; un mur a sa tête et son pied.
    for (cote, pied, bord) in [(0, 0, 1), (1, 6, 5)] {
        let nature = |q: &Station| if q.mur[cote] { "VRD_MUR" } else if q.deblai[cote] { "VRD_TALUS_DEBLAI" } else { "VRD_TALUS_REMBLAI" };
        let mut i = 0;
        while i < s.len() {
            let n = nature(&s[i]);
            let j = (i..s.len()).find(|j| nature(&s[*j]) != n).unwrap_or(s.len());
            // La ligne va jusqu'au premier profil de la suivante, sauf entre un mur et un talus.
            let fin = if j < s.len() && n != "VRD_MUR" && !s[j].mur[cote] { j + 1 } else { j };
            d.ligne3d(n, s[i..fin].iter().map(|q| q.q[pied]));
            if n == "VRD_MUR" { d.ligne3d(n, s[i..fin].iter().map(|q| q.q[bord])); }
            i = j;
        }
    }
    for (t, q) in tabules(e) {
        d.ligne3d("VRD_PROFILS", q.q.iter().copied());
        d.texte("VRD_NUMEROS", [q.q[0][0], q.q[0][1]], 1.0, false, &format!("P{}", t.n));
    }
    d.faces("VRD_MNT_PROJET", &bandes(s, &[1, 2, 3, 4]));
    d.faces("VRD_MNT_TALUS", &bandes(s, &[0, 5]));
    d.fini()
}

// ---------------------------------------------------------------- valeurs communes au dessin et à la fiche

/// Nombre à la française.
fn nb(v: f64, d: usize) -> String { let t = format!("{v:.d$}"); (if t.trim_start_matches(['-', '0', '.']).is_empty() { t.trim_start_matches('-') } else { &t }).replace('.', ",") }

/// Profils tabulés : numéro, et profil de calcul au même endroit.
fn tabules(e: &Etude) -> Vec<(&Tabule, &Station)> {
    e.tabulation.iter().filter_map(|t| e.stations.iter().min_by(|a, b| (a.s - t.s).abs().total_cmp(&(b.s - t.s).abs())).map(|q| (t, q))).collect()
}

/// Largeur de chaussée et dévers d'un côté (0 à gauche, 1 à droite) ; négatif : la chaussée descend depuis l'axe.
fn rive(q: &Station, cote: usize) -> (f64, f64) {
    let (a, r) = (q.q[3], q.q[[2, 4][cote]]);
    let l = (r[0] - a[0]).hypot(r[1] - a[1]);
    (l, (r[2] - a[2]) / l)
}

/// Tronçon de la courbe projet : pente, ou cercle de raccordement.
/// Pente (m/m), ou rayon du cercle : positif en creux, négatif en sommet, comme dans Covadis.
enum Troncon { Pente(f64), Cercle(f64) }

fn troncons(e: &Etude) -> Vec<(f64, f64, Troncon)> {
    let l = &e.long;
    let mut out = Vec::new();
    let pente = |i: usize| (l[i + 1].z - l[i].z) / (l[i + 1].s - l[i].s);
    for i in 0..l.len() - 1 {
        let (de, a) = (cercle(l, i).map_or(l[i].s, |c| c.a), cercle(l, i + 1).map(|c| (c.de, c.a)));
        out.push((de, a.map_or(l[i + 1].s, |c| c.0), Troncon::Pente(pente(i))));
        if let Some((b, c)) = a { out.push((b, c, Troncon::Cercle(if pente(i + 1) > pente(i) { l[i + 1].r } else { -l[i + 1].r }))); }
    }
    out
}

fn nom_element(q: &Element) -> &'static str { if q.k0 != q.k1 { "Clothoïde" } else if q.k0 == 0.0 { "Droite" } else { "Arc" } }

/// Demi-profil type : ses talus de déblai et de remblai. La plate-forme est la même pour tous.
struct ProfilType { nom: String, talus: [Talus; 2] }

/// Talus de déblai et de remblai d'un côté d'une station.
fn talus_de(e: &Etude, sections: [Option<usize>; 2]) -> [Talus; 2] {
    let g = &e.reglages;
    let courant = [Talus { p: g.talus_deblai, nom: g.nom_deblai.clone() }, Talus { p: g.talus_remblai, nom: g.nom_remblai.clone() }];
    [0, 1].map(|n| sections[n].and_then(|i| e.sections[i].talus(n)).unwrap_or(&courant[n]).clone())
}

/// Un profil courant, puis un par couple de talus différent.
fn profils_types(e: &Etude) -> Vec<ProfilType> {
    let mut out = vec![ProfilType { nom: "VRD_COURANT".into(), talus: talus_de(e, [None; 2]) }];
    for s in e.stations.iter().flat_map(|q| q.sections) {
        if s == [None; 2] { continue; }
        let talus = talus_de(e, s);
        if out.iter().all(|t| t.talus != talus) { out.push(ProfilType { nom: format!("VRD_SECTION_{}", out.len()), talus }); }
    }
    out
}

/// Profil type d'un côté d'un profil tabulé.
fn affecte<'a>(e: &Etude, types: &'a [ProfilType], q: &Station, cote: usize) -> &'a ProfilType {
    let talus = talus_de(e, q.sections[cote]);
    types.iter().find(|t| t.talus == talus).unwrap_or(&types[0])
}

/// Pente de talus : en %, comme Covadis la demande, avec le nom du mur.
fn pente_talus(t: &Talus) -> String { format!("{} %{}", nb(100.0 * t.p, 2), t.nom.as_ref().map_or(String::new(), |n| format!(" ({n}, fruit 1/{})", nb(t.p, 0)))) }

/// Lignes « Projet » et « Fond de forme » du demi-profil, depuis l'axe. Le fond de forme passe sous l'accotement ; son bord a un fruit de 1/1000.
fn plateforme_type(e: &Etude) -> ([[f64; 2]; 3], [[f64; 2]; 4]) {
    let g = &e.reglages;
    let (c, d) = (g.chaussee / 2.0, g.devers);
    let rive = [c, -c * d];
    let bord = [c + g.accotement, rive[1] - g.accotement * d.max(0.04)];
    let recul = g.epaisseur() / 1000.0;
    ([[0.0, 0.0], rive, bord], [[0.0, -g.epaisseur()], [c - recul, rive[1] - g.epaisseur()], [bord[0] - recul, bord[1] - g.epaisseur()], bord])
}

// ---------------------------------------------------------------- profil en long dessiné

/// Hauteurs multipliées par cinq : 1/500 en longueur, 1/100 en hauteur.
const ANAMORPHOSE: f64 = 5.0;

fn profil_en_long(e: &Etude) -> String {
    let mut d = Dxf::nouveau([0.0; 2], &[("VRD_PL_TN", 32), ("VRD_PL_DROITES", 3), ("VRD_PL_COURBES", 4), ("VRD_PL_PENTES", 9), ("VRD_PL_RAPPEL", 8), ("VRD_PL_CARTOUCHE", 7), ("VRD_PL_TEXTES", 7)]);
    let s = &e.stations;
    let bas = s.iter().map(|q| q.z.min(q.tn)).chain(e.long.iter().map(|q| q.z)).fold(f64::MAX, f64::min);
    let pc = ((bas - 2.0) / 5.0).floor() * 5.0;
    let y = |z: f64| (z - pc) * ANAMORPHOSE;
    let fin = e.axe.longueur();
    d.plane("VRD_PL_TN", &s.iter().map(|q| [q.s, y(q.tn)]).collect::<Vec<_>>());
    // Ligne rouge : pentes en vert, cercles en cyan.
    for (a, b, t) in troncons(e) {
        let n = if matches!(t, Troncon::Pente(_)) { 1 } else { (b - a).ceil() as usize };
        let l: Vec<_> = (0..=n).map(|i| { let s = a + (b - a) * i as f64 / n as f64; [s, y(altitude(&e.long, s).0)] }).collect();
        d.plane(if n == 1 && matches!(t, Troncon::Pente(_)) { "VRD_PL_DROITES" } else { "VRD_PL_COURBES" }, &l);
    }
    // Alignements droits prolongés jusqu'à leurs croisements : à reprendre par accrochage, puis à raccorder au rayon écrit.
    for w in e.long.windows(2) { d.plane("VRD_PL_PENTES", &[[w[0].s, y(w[0].z)], [w[1].s, y(w[1].z)]]); }
    for q in e.long.iter().filter(|q| q.r > 0.0) { d.texte("VRD_PL_PENTES", [q.s, y(q.z) + 3.0], 1.0, false, &format!("R = {}", nb(q.r, 0))); }
    d.texte("VRD_PL_TEXTES", [-22.0, 1.5], 1.0, false, &format!("Plan de comparaison : {} m", nb(pc, 2)));
    d.texte("VRD_PL_TEXTES", [fin / 2.0, y(s.iter().map(|q| q.z.max(q.tn)).fold(f64::MIN, f64::max)) + 12.0], 2.0, false, "Profil en long 1, longueurs 1/500, hauteurs 1/100");

    let t = tabules(e);
    type Cote = Box<dyn Fn(&Station) -> String>;
    let debout: [(&str, Cote); 6] = [
        ("Altitudes TN", Box::new(|q| nb(q.tn, 2))), ("Altitudes Projet", Box::new(|q| nb(q.z, 2))), ("Écarts Projet - TN", Box::new(|q| nb(q.z - q.tn, 2))),
        ("Abscisses", Box::new(|q| nb(q.s, 2))), ("Dévers Gauche (%)", Box::new(|q| nb(100.0 * rive(q, 0).1, 2))), ("Dévers Droit (%)", Box::new(|q| nb(100.0 * rive(q, 1).1, 2)))];
    let mut haut = 0.0;
    let mut bande = |d: &mut Dxf, h: f64, nom: &str| {
        let milieu = haut - h / 2.0;
        haut -= h;
        d.plane("VRD_PL_CARTOUCHE", &[[-45.0, haut + h], [fin, haut + h], [fin, haut], [-45.0, haut], [-45.0, haut + h]]);
        d.texte("VRD_PL_TEXTES", [-22.0, milieu], 1.0, false, nom);
        milieu
    };
    let m = bande(&mut d, 5.0, "Numéro de profils en travers");
    // Les cotes de profils trop proches s'écartent, reliées à leur vraie place par un trait brisé.
    let mut places: Vec<f64> = Vec::new();
    for (_, q) in &t { places.push(places.last().map_or(q.s, |p| q.s.max(p + 1.5))); }
    for ((t, q), x) in t.iter().zip(&places) {
        d.texte("VRD_PL_TEXTES", [*x, m - 0.4], 1.0, true, &format!("P{}", t.n));
        d.plane("VRD_PL_RAPPEL", &[[q.s, 0.0], [*x, -0.8]]);
    }
    // Lignes du cartouche dans l'ordre de Covadis : les dévers viennent en dernier.
    let cotes = |d: &mut Dxf, m: f64, cote: &Cote| for ((_, q), x) in t.iter().zip(&places) { d.texte("VRD_PL_TEXTES", [*x, m], 1.0, true, &cote(q)); };
    for (nom, cote) in &debout[..4] { let m = bande(&mut d, 8.0, nom); cotes(&mut d, m, cote); }
    let m = bande(&mut d, 5.0, "Distances partielles");
    for w in t.windows(2) { d.dans("VRD_PL_TEXTES", [w[0].1.s, w[1].1.s], m, &[nb(w[1].1.s - w[0].1.s, 2)]); }
    let limite = |d: &mut Dxf, x: f64, m: f64| d.plane("VRD_PL_CARTOUCHE", &[[x, m - 3.0], [x, m + 3.0]]);
    let m = bande(&mut d, 6.0, "Pentes et rampes");
    for (a, b, q) in troncons(e) {
        limite(&mut d, b, m);
        d.dans("VRD_PL_TEXTES", [a, b], m, &[match q { Troncon::Pente(p) => format!("{} {} %", if p < 0.0 { "PENTE" } else { "RAMPE" }, nb(100.0 * p, 3)), Troncon::Cercle(r) => format!("RC = {}", nb(r, 2)) }, format!("L = {}", nb(b - a, 2))]);
    }
    let m = bande(&mut d, 6.0, "Alignements droits et courbes");
    for q in e.axe.elements() {
        limite(&mut d, q.s + q.l, m);
        let r = 1.0 / q.k0.abs().max(q.k1.abs());
        d.dans("VRD_PL_TEXTES", [q.s, q.s + q.l], m, &[match nom_element(q) { "Droite" => "DROITE".into(), "Arc" => format!("R = {}", nb(r, 2)), _ => format!("A = {}", nb((r * q.l).sqrt(), 2)) }, format!("L = {}", nb(q.l, 2))]);
    }
    for (nom, cote) in &debout[4..] { let m = bande(&mut d, 8.0, nom); cotes(&mut d, m, cote); }
    for (_, q) in &t { d.plane("VRD_PL_RAPPEL", &[[q.s, 0.0], [q.s, y(q.z.max(q.tn))]]); }
    d.fini()
}

// ---------------------------------------------------------------- demi-profils types, à l'échelle 1

fn dessin_types(e: &Etude, types: &[ProfilType]) -> String {
    let mut d = Dxf::nouveau([0.0; 2], &[("VRD_PT_PROJET", 1), ("VRD_PT_FOND_DE_FORME", 5), ("VRD_PT_COUCHES", 8), ("VRD_PT_TALUS_DEBLAI", 30), ("VRD_PT_TALUS_REMBLAI", 94), ("VRD_PT_TEXTES", 7)]);
    let (projet, fond) = plateforme_type(e);
    for (i, t) in types.iter().enumerate() {
        let x = i as f64 * 20.0;
        let place = |l: &[[f64; 2]]| l.iter().map(|p| [p[0] + x, p[1]]).collect::<Vec<_>>();
        d.plane("VRD_PT_PROJET", &place(&projet));
        d.plane("VRD_PT_FOND_DE_FORME", &place(&fond));
        // Contour fermé de chaque couche, avec son nom à gauche de l'axe.
        let mut haut = 0.0;
        for q in &e.reglages.couches {
            let l = if q.large { &projet[..] } else { &projet[..2] };
            let mut c: Vec<_> = l.iter().map(|p| [p[0], p[1] - haut]).chain(l.iter().rev().map(|p| [p[0], p[1] - haut - q.e])).collect();
            c.push(c[0]);
            d.plane("VRD_PT_COUCHES", &place(&c));
            d.texte("VRD_PT_TEXTES", [x - 1.5, -haut - q.e / 2.0], (0.6 * q.e).min(0.12), false, &format!("{}, {} m", q.nom, nb(q.e, 3)));
            haut += q.e;
        }
        // Amorces de deux mètres de haut : la vraie longueur vient du terrain.
        let b = projet[2];
        for (calque, sens, q) in [("VRD_PT_TALUS_DEBLAI", 2.0, &t.talus[0]), ("VRD_PT_TALUS_REMBLAI", -2.0, &t.talus[1])] {
            d.plane(calque, &place(&[b, [b[0] + 2.0 / q.p, b[1] + sens]]));
            d.texte("VRD_PT_TEXTES", [x + b[0] + 2.0 / q.p + 2.6, b[1] + sens], 0.15, false, &format!("{} {}", if sens > 0.0 { "Déblai" } else { "Remblai" }, pente_talus(q)));
        }
        d.texte("VRD_PT_TEXTES", [x + b[0] / 2.0, 3.2], 0.3, false, &t.nom);
        for (p, v, o) in [(projet[1], "CHAUSSÉE", 0.35), (projet[2], "ACCOTEMENT", 0.7)] { d.texte("VRD_PT_TEXTES", [x + p[0], p[1] + o], 0.12, false, v); }
    }
    d.fini()
}

// ---------------------------------------------------------------- fiche de reconstruction

fn fiche(x: &Export, e: &Etude, types: &[ProfilType]) -> String {
    let mut o = String::new();
    let g = &e.reglages;
    let gisement = |a: f64| nb((100.0 - a * 200.0 / PI).rem_euclid(400.0), 4);
    let _ = writeln!(o, "VRD-ISSIMO : reconstruction du projet sous Covadis\nExport du {} à {}. Coordonnées RGF93 / Lambert-93, altitudes NGF-IGN69.\n", x.date, x.heure);
    o.push_str(concat!("ORDRE DES OPÉRATIONS\nNoms de commandes relevés dans le manuel de Covadis 16, à retrouver dans votre version.\n",
        "1. Importer 1-projet.xml : axe en plan, courbe projet et surfaces.\n",
        "   Si l'axe n'arrive pas : convertir la polyligne du calque VRD_AXE de 2-plan-3d.dxf.\n",
        "2. Tabuler l'axe aux abscisses du tableau « Affectation et variations ».\n",
        "3. Dessiner le profil en long du terrain à partir de la surface TN.\n",
        "   Si la courbe projet n'arrive pas : tracer les pentes, puis les raccordements circulaires, avec le tableau « Courbe projet ».\n",
        "   Le dessin 3-profil-en-long.dxf sert de contrôle ; ses alignements sont dans le calque VRD_PL_PENTES.\n",
        "4. Ouvrir 4-profils-types.dxf. Pour chaque demi-profil : Fichier, Nouveau, puis Outils, Convertir une polyligne.\n",
        "   Choisir du côté de l'axe la polyligne Projet, puis Fond de forme ; répondre Entrée pour Talus.\n",
        "   Créer les talus avec l'assistant de création d'un talus, au bord de la plate-forme, avec les pentes du tableau : il pose\n",
        "   aussi le point de test et les entrées en terre.\n",
        "   Couches : menu Couches, Définir par épaisseur (dZ) ou par contour, d'après le calque VRD_PT_COUCHES et\n",
        "   le tableau « Couches de chaussée ».\n",
        "5. Typer les deux points CHAUSSÉE et ACCOTEMENT, et construire le fond de forme par rapport à la chaussée.\n",
        "6. Affecter les demi-profils aux tabulations, à gauche et à droite, avec le décapage.\n",
        "7. Associer aux points typés leur trajectoire 3D de 2-plan-3d.dxf, qui porte dévers et surlargeurs :\n",
        "   CHAUSSÉE suit VRD_RIVE_G et VRD_RIVE_D, ACCOTEMENT suit VRD_ACCOTEMENT_G et VRD_ACCOTEMENT_D.\n",
        "   Sinon, saisir les dévers et les largeurs du tableau.\n",
        "8. Calculer, puis comparer les volumes à ceux de la fin de cette fiche.\n\n"));

    let a = e.axe.en(0.0);
    let _ = writeln!(o, "AXE EN PLAN\nOrigine : E {}  N {}\n{:<4}{:<12}{:>12}{:>12}{:>12}{:>12}{:>14}{:>16}{:>16}", nb(a.x + x.e0, 4), nb(a.y + x.n0, 4), "N°", "Élément", "Longueur", "Abs. fin", "Rayon", "Param. A", "Gisement (gr)", "E fin", "N fin");
    for (i, q) in e.axe.elements().iter().enumerate() {
        let (r, f) = (1.0 / q.k0.abs().max(q.k1.abs()), q.en(q.l));
        let courbe = q.k0 != 0.0 || q.k1 != 0.0;
        let sens = if !courbe { "" } else if q.k0 + q.k1 > 0.0 { " G" } else { " D" };
        let _ = writeln!(o, "{:<4}{:<12}{:>12}{:>12}{:>12}{:>12}{:>14}{:>16}{:>16}", i + 1, format!("{}{sens}", nom_element(q)), nb(q.l, 4), nb(q.s + q.l, 4),
            if courbe { nb(r, 3) } else { String::new() }, if q.k0 != q.k1 { nb((r * q.l).sqrt(), 4) } else { String::new() }, gisement(q.en(0.0).a), nb(f.x + x.e0, 4), nb(f.y + x.n0, 4));
    }
    let _ = writeln!(o, "G : courbe à gauche. D : courbe à droite. Le gisement est celui du début de l'élément.\n\nCOURBE PROJET\n{:<10}{:>12}{:>12}{:>12}{:>16}", "Sommet", "Abscisse", "Altitude", "Rayon", "Pente ensuite");
    for (i, q) in e.long.iter().enumerate() {
        let p = e.long.get(i + 1).map_or(String::new(), |s| format!("{} %", nb(100.0 * (s.z - q.z) / (s.s - q.s), 4)));
        let _ = writeln!(o, "{:<10}{:>12}{:>12}{:>12}{:>16}", i + 1, nb(q.s, 4), nb(q.z, 4), if q.r > 0.0 { nb(q.r, 2) } else { String::new() }, p);
    }
    let _ = writeln!(o, "Un sommet est le croisement de deux pentes : la route passe au-dessus ou au-dessous, sur le cercle.\n\nÉléments\n{:<12}{:>12}{:>12}{:>12}{:>14}", "Type", "Abs. début", "Abs. fin", "Longueur", "Valeur");
    for (a, b, q) in troncons(e) {
        let (nom, v) = match q { Troncon::Pente(p) => (if p < 0.0 { "Pente" } else { "Rampe" }, format!("{} %", nb(100.0 * p, 4))), Troncon::Cercle(r) => (if r < 0.0 { "Saillant" } else { "Rentrant" }, format!("R {}", nb(r.abs(), 2))) };
        let _ = writeln!(o, "{:<12}{:>12}{:>12}{:>12}{:>14}", nom, nb(a, 4), nb(b, 4), nb(b - a, 4), v);
    }

    let (projet, fond) = plateforme_type(e);
    let _ = writeln!(o, "\nDEMI-PROFILS TYPES\nUn demi-profil sert à gauche comme à droite. Points depuis l'axe : distance et dénivelée en mètres.");
    let ligne = |l: &[[f64; 2]]| l.iter().map(|p| format!("({} ; {})", nb(p[0], 4), nb(p[1], 4))).collect::<Vec<_>>().join("  ");
    let _ = writeln!(o, "Projet : {}\nFond de forme : {}", ligne(&projet), ligne(&fond));
    let _ = writeln!(o, "Demi-chaussée {} m à {} %, accotement {} m à {} %, structure {} m.", nb(g.chaussee / 2.0, 3), nb(-100.0 * g.devers, 2), nb(g.accotement, 3), nb(-100.0 * g.devers.max(0.04), 2), nb(g.epaisseur(), 3));
    let _ = writeln!(o, "L'accotement prend la pente de la chaussée quand elle descend plus fort que lui.");
    for t in types { let _ = writeln!(o, "{:<16}déblai {}, remblai -{}", t.nom, pente_talus(&t.talus[0]), pente_talus(&t.talus[1])); }

    if !g.couches.is_empty() {
        let _ = writeln!(o, "\nCOUCHES DE CHAUSSÉE\nDe la surface au fond de forme. Surlargeur : au-delà du bord de chaussée. Fermetures verticales.\n{:<28}{:>14}{:>16}{:>14}{:>14}", "Matériau", "Épaisseur (m)", "Surlargeur (m)", "Surface (m²)", "Volume (m³)");
        for m in &e.couches {
            let (ep, sl) = m.rang.map_or((String::new(), String::new()), |i| (nb(g.couches[i].e, 3), nb(if g.couches[i].large { g.accotement } else { 0.0 }, 3)));
            let _ = writeln!(o, "{:<28}{:>14}{:>16}{:>14}{:>14}", m.nom, ep, sl, nb(m.surface, 0), nb(m.volume, 1));
        }
        if e.couches.iter().any(|m| m.rang.is_none()) { let _ = writeln!(o, "Accotements : remplissage à côté des couches limitées à la chaussée."); }
    }

    let _ = writeln!(o, "\nAFFECTATION ET VARIATIONS\nDécapage : {} m. Dévers négatif : la chaussée descend depuis l'axe. Largeur : de l'axe au bord de chaussée.", nb(g.decapage, 2));
    let _ = writeln!(o, "{:<8}{:>12}  {:<16}{:<16}{:>12}{:>12}{:>12}{:>12}  {}", "Profil", "Abscisse", "Type gauche", "Type droit", "Dévers G %", "Dévers D %", "Largeur G", "Largeur D", "Nature");
    for (t, q) in tabules(e) {
        let ((lg, dg), (ld, dd)) = (rive(q, 0), rive(q, 1));
        let _ = writeln!(o, "{:<8}{:>12}  {:<16}{:<16}{:>12}{:>12}{:>12}{:>12}  {}", format!("P{}", t.n), nb(q.s, 3), affecte(e, types, q, 0).nom, affecte(e, types, q, 1).nom, nb(100.0 * dg, 2), nb(100.0 * dd, 2), nb(lg, 3), nb(ld, 3), t.nature);
    }
    let v = e.volumes;
    let _ = writeln!(o, "\nVOLUMES À RETROUVER\nDéblai {} m³, remblai {} m³, décapage {} m³.\nLe terrain vient de l'IGN : avec un levé topographique, ces volumes changeront.", nb(v.deblai, 0), nb(v.remblai, 0), nb(v.decapage, 0));
    // Le Bloc-notes et AutoCAD attendent des fins de ligne Windows ; la marque d'ordre fait reconnaître les accents.
    format!("\u{feff}{}", o.replace('\n', "\r\n"))
}
